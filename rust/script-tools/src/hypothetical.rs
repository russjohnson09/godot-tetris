//! Hypothetical ("what if free models were not used") OpenRouter
//! cost of an OpenCode run.
//!
//! At the end of a run the runner snapshots `opencode stats
//! --all --json --models` before and after the run, diffs the
//! per-model token counts, pulls live per-token pricing from
//! OpenRouter's public model catalog (`GET /api/v1/models`, no
//! auth needed), resolves each used model to a paid counterpart
//! (a `:free` model's paid twin where one exists; a named
//! reference model for router aliases such as `openrouter/free`,
//! which have no paid twin), and prices the tokens. The result
//! is posted to Slack next to the actual billed cost.
//!
//! OpenRouter's own per-model activity endpoint
//! (`GET /api/v1/activity`) would be the server-side source for
//! token use, but it requires a *management* key — this repo's
//! workflows only pass the ordinary inference key (verified:
//! the endpoint answers 403 "Only management keys can fetch
//! activity for an account"). OpenCode's local stats store is
//! what the runner can read without new secrets, and it records
//! exactly the tokens OpenCode sent. See
//! `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.

use crate::slack::run_curl;
use std::collections::BTreeMap;

/// Env var naming the paid reference model used for models with
/// no paid twin (notably the `openrouter/free` router).
pub const REFERENCE_MODEL_ENV: &str = "OPENROUTER_HYPOTHETICAL_MODEL";

/// Default reference model when [`REFERENCE_MODEL_ENV`] is unset:
/// a cheap, capable coding model whose catalog pricing stands in
/// for "what this run would have cost paid". Override with the
/// env var (any priced catalog slug) to model a pricier
/// alternative.
pub const DEFAULT_REFERENCE_MODEL: &str = "deepseek/deepseek-chat-v3.1";

/// The reference model: `OPENROUTER_HYPOTHETICAL_MODEL` when set
/// and non-empty, else [`DEFAULT_REFERENCE_MODEL`].
pub fn reference_model() -> String {
    match std::env::var(REFERENCE_MODEL_ENV) {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => DEFAULT_REFERENCE_MODEL.to_string(),
    }
}

/// Fetch OpenRouter's public model catalog (no auth required) as
/// raw JSON. Pricing in it is USD **per token**, encoded as
/// strings (e.g. `"prompt":"0.00000025"` is $0.25 per million
/// input tokens).
pub fn fetch_pricing_catalog() -> Result<String, String> {
    run_curl(&["-fsS", "https://openrouter.ai/api/v1/models"])
}

/// Token use for one model, from `opencode stats --json`.
/// `reasoning` is reported separately by OpenCode and is
/// disjoint from `output` there (a step can have
/// `reasoning > output`), while OpenRouter bills reasoning as
/// part of completion tokens — so billing adds the two.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelUsage {
    /// Catalog-style model slug, e.g. `openrouter/free` or
    /// `deepseek/deepseek-chat-v3.1:free`.
    pub model_id: String,
    /// LLM steps (requests) attributed to this model.
    pub steps: i64,
    pub input: i64,
    pub output: i64,
    pub reasoning: i64,
    pub cache_read: i64,
    pub cache_write: i64,
}

impl ModelUsage {
    /// Billed completion tokens: visible output + reasoning.
    pub fn completion_tokens(&self) -> i64 {
        self.output + self.reasoning
    }

    pub fn total_tokens(&self) -> i64 {
        self.input + self.completion_tokens() + self.cache_read + self.cache_write
    }
}

/// One model's USD-per-token catalog pricing. Cache rates are
/// `None` when the catalog lists none for the model (callers
/// then price cache tokens at the prompt rate).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPricing {
    pub prompt: f64,
    pub completion: f64,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

impl ModelPricing {
    /// Usable for a hypothetical paid price: free variants are
    /// priced `0` and router aliases (e.g. `openrouter/auto`)
    /// `-1`; neither can price a paid run.
    pub fn is_priced(&self) -> bool {
        self.prompt > 0.0 || self.completion > 0.0
    }
}

/// Parse the string value of `"field"` starting the search at
/// `from`; returns the value and the offset just past it.
fn parse_json_string_at(json: &str, field: &str, from: usize) -> Option<(String, usize)> {
    let needle = format!("\"{}\"", field);
    let pos = json[from..].find(&needle).map(|p| p + from)?;
    let mut idx = pos + needle.len();
    idx += json[idx..].len() - json[idx..].trim_start().len();
    if !json[idx..].starts_with(':') {
        return None;
    }
    idx += 1;
    idx += json[idx..].len() - json[idx..].trim_start().len();
    if !json[idx..].starts_with('"') {
        return None;
    }
    idx += 1;
    let rest = &json[idx..];
    let mut value = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((value, idx + i + 1)),
            '\\' => {
                let (_, escaped) = chars.next()?;
                value.push(escaped);
            }
            _ => value.push(c),
        }
    }
    None
}

/// Parse an integer JSON field (`"field": 123`) starting the
/// search at `from`; returns the value and the offset just past
/// the number.
fn parse_json_int_at(json: &str, field: &str, from: usize) -> Option<(i64, usize)> {
    let needle = format!("\"{}\"", field);
    let pos = json[from..].find(&needle).map(|p| p + from)?;
    let after_start = pos + needle.len();
    let after = json[after_start..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    let value_start = json.len() - after.len();
    let mut end = value_start;
    for (i, c) in after.char_indices() {
        if c.is_ascii_digit() || c == '-' {
            end = value_start + i + c.len_utf8();
        } else {
            break;
        }
    }
    if end == value_start {
        return None;
    }
    json[value_start..end].parse::<i64>().ok().map(|v| (v, end))
}

/// Parse a pricing field that OpenRouter encodes either as a
/// string (`"prompt":"0.00000025"`) or (rarely) a bare number.
fn parse_pricing_value(segment: &str, field: &str) -> Option<f64> {
    let needle = format!("\"{}\"", field);
    let pos = segment.find(&needle)?;
    let after = segment[pos + needle.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    if let Some(rest) = after.strip_prefix('"') {
        let end = rest.find('"')?;
        rest[..end].trim().parse::<f64>().ok()
    } else {
        let token: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
            .collect();
        if token.is_empty() || token == "-" || token == "+" {
            None
        } else {
            token.parse::<f64>().ok()
        }
    }
}

/// Extract one model's base pricing from a catalog JSON body.
///
/// Finds the model's `"id"` entry, then reads `prompt` /
/// `completion` / `input_cache_read` / `input_cache_write` from
/// its `pricing` object. The segment is bounded at the model's
/// `overrides` tier (whose prompt-size/weekend rates differ) so
/// the base rates — the first occurrences — are what get read.
/// Returns `None` when the model is absent or has no numeric
/// base pricing.
pub fn pricing_for_model(catalog_json: &str, slug: &str) -> Option<ModelPricing> {
    // Locate this model's object: an `"id":"<slug>"` entry, with
    // optional whitespace around the colon.
    let mut search_from = 0;
    let id_pos = loop {
        let pos = catalog_json[search_from..].find("\"id\"")? + search_from;
        let (value, _) = parse_json_string_at(catalog_json, "id", pos)?;
        if value == slug {
            break pos;
        }
        search_from = pos + 4;
    };
    let pricing_pos = catalog_json[id_pos..]
        .find("\"pricing\"")
        .map(|p| p + id_pos)?;
    let mut seg_end = catalog_json.len();
    if let Some(o) = catalog_json[pricing_pos..].find("\"overrides\"") {
        seg_end = seg_end.min(pricing_pos + o);
    }
    if let Some(n) = catalog_json[pricing_pos + 1..].find("\"id\"") {
        seg_end = seg_end.min(pricing_pos + 1 + n);
    }
    let segment = &catalog_json[pricing_pos..seg_end];
    Some(ModelPricing {
        prompt: parse_pricing_value(segment, "prompt")?,
        completion: parse_pricing_value(segment, "completion")?,
        cache_read: parse_pricing_value(segment, "input_cache_read"),
        cache_write: parse_pricing_value(segment, "input_cache_write"),
    })
}

/// How a used model's paid pricing was resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// The model itself is a priced catalog model.
    AsIs,
    /// A `:free` model's paid twin (suffix stripped).
    PaidTwin,
    /// The reference model (router/free aliases have no twin).
    ReferenceModel,
}

impl Resolution {
    pub fn describe(&self) -> &'static str {
        match self {
            Resolution::AsIs => "as-is",
            Resolution::PaidTwin => "paid twin",
            Resolution::ReferenceModel => "reference model",
        }
    }
}

/// Resolve the paid pricing to apply for `model_id` against a
/// catalog body, returning `(catalog slug used, how, pricing)`:
///
/// 1. A `:free` model's paid twin (slug with `:free` stripped),
///    when it exists in the catalog with usable pricing.
/// 2. The model itself, when it is already a priced model.
/// 3. The `reference` model, for slugs with no paid twin whose
///    catalog pricing is unusable — the `openrouter/free`
///    router ($0), `-1`-priced router aliases, and `:free`
///    variants whose base model is not in the catalog.
///
/// `None` for a model that is not in the catalog at all (and is
/// not a `:free` variant): its pricing would be a guess, so it
/// is reported as unpriced and excluded rather than silently
/// priced as something else.
pub fn resolve_pricing(
    model_id: &str,
    catalog_json: &str,
    reference: &str,
) -> Option<(String, Resolution, ModelPricing)> {
    let free_base = model_id.strip_suffix(":free");
    if let Some(base) = free_base {
        if let Some(pricing) = pricing_for_model(catalog_json, base) {
            if pricing.is_priced() {
                return Some((base.to_string(), Resolution::PaidTwin, pricing));
            }
        }
    }
    let own = pricing_for_model(catalog_json, model_id);
    if let Some(pricing) = &own {
        if pricing.is_priced() {
            return Some((model_id.to_string(), Resolution::AsIs, pricing.clone()));
        }
    }
    let reference_usable = free_base.is_some() || own.is_some();
    if reference_usable
        && !reference.is_empty()
        && reference != model_id
        && free_base != Some(reference)
    {
        if let Some(pricing) = pricing_for_model(catalog_json, reference) {
            if pricing.is_priced() {
                return Some((reference.to_string(), Resolution::ReferenceModel, pricing));
            }
        }
    }
    None
}

/// Parse per-model token use out of an `opencode stats --json`
/// body. Uses the `models` array (exact integers, unlike the
/// humanized text output); each entry is
/// `{model:{id,providerID,variant}, steps, tokens:{input,
/// output, reasoning, cache:{read, write}}, cost}`. When a
/// model's `id` carries no `/`, the provider is prepended so
/// the result is a catalog slug. Log noise before the JSON
/// object is tolerated. Returns `None` when no `models` array
/// or a malformed entry is found.
pub fn parse_stats_json(json: &str) -> Option<Vec<ModelUsage>> {
    let models_pos = json.find("\"models\"")?;
    let array_start = json[models_pos..].find('[').map(|p| p + models_pos)?;
    let mut usages = Vec::new();
    let mut cursor = array_start;
    while let Some((model_id, after_id)) = parse_json_string_at(json, "id", cursor) {
        // A following entry's id must not be consumed as this
        // entry's fields: entries are ordered id -> steps ->
        // tokens, so parse forward from after the id and stop
        // the entry at the next `"model"` object.
        let provider = parse_json_string_at(json, "providerID", after_id)
            .map(|(v, _)| v)
            .unwrap_or_default();
        let (steps, p) = parse_json_int_at(json, "steps", after_id)?;
        let (input, p) = parse_json_int_at(json, "input", p)?;
        let (output, p) = parse_json_int_at(json, "output", p)?;
        let (reasoning, p) = parse_json_int_at(json, "reasoning", p)?;
        let (cache_read, p) = parse_json_int_at(json, "read", p)?;
        let (cache_write, p) = parse_json_int_at(json, "write", p)?;
        let model_id = if model_id.contains('/') || provider.is_empty() {
            model_id
        } else {
            format!("{}/{}", provider, model_id)
        };
        usages.push(ModelUsage {
            model_id,
            steps,
            input,
            output,
            reasoning,
            cache_read,
            cache_write,
        });
        cursor = p;
    }
    if usages.is_empty() {
        None
    } else {
        Some(usages)
    }
}

/// Per-model token use of one run: `after` minus `before`,
/// field-wise, clamped at 0 (a stats-window reset mid-run
/// would otherwise produce nonsense estimates). Models present
/// only in `before` (usage vanished) drop out. Order follows
/// `after`.
pub fn diff_model_usage(before: &[ModelUsage], after: &[ModelUsage]) -> Vec<ModelUsage> {
    let before_by_id: BTreeMap<&str, &ModelUsage> =
        before.iter().map(|u| (u.model_id.as_str(), u)).collect();
    let delta = |after_v: i64, before_v: i64| (after_v - before_v).max(0);
    after
        .iter()
        .map(|a| {
            let b = before_by_id.get(a.model_id.as_str()).copied();
            let sub =
                |av: i64, get: &dyn Fn(&ModelUsage) -> i64| delta(av, b.map(get).unwrap_or(0));
            ModelUsage {
                model_id: a.model_id.clone(),
                steps: sub(a.steps, &|u: &ModelUsage| u.steps),
                input: sub(a.input, &|u: &ModelUsage| u.input),
                output: sub(a.output, &|u: &ModelUsage| u.output),
                reasoning: sub(a.reasoning, &|u: &ModelUsage| u.reasoning),
                cache_read: sub(a.cache_read, &|u: &ModelUsage| u.cache_read),
                cache_write: sub(a.cache_write, &|u: &ModelUsage| u.cache_write),
            }
        })
        .filter(|u| u.total_tokens() > 0 || u.steps > 0)
        .collect()
}

/// One model's priced contribution to a hypothetical report.
#[derive(Debug, Clone, PartialEq)]
pub struct PricedModel {
    pub model_id: String,
    pub priced_as: String,
    pub resolution: Resolution,
    pub usage: ModelUsage,
    pub prompt_usd: f64,
    pub completion_usd: f64,
    pub cache_read_usd: f64,
    pub cache_write_usd: f64,
    pub total_usd: f64,
}

/// The hypothetical paid cost of one run's token use.
#[derive(Debug, Clone, PartialEq)]
pub struct HypotheticalReport {
    pub total_usd: f64,
    pub prompt_usd: f64,
    pub completion_usd: f64,
    pub cache_read_usd: f64,
    pub cache_write_usd: f64,
    pub priced: Vec<PricedModel>,
    /// Used models with no resolvable pricing (excluded).
    pub unpriced: Vec<String>,
    pub input_tokens: i64,
    pub completion_tokens: i64,
    pub reasoning_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub steps: i64,
    pub reference_model: String,
}

/// Price one run's (already diffed) token use at paid catalog
/// rates: input × prompt + (output + reasoning) × completion +
/// cache-read/write × their catalog rates (falling back to the
/// prompt rate when the catalog lists no cache rate).
pub fn estimate_cost(
    usages: &[ModelUsage],
    catalog_json: &str,
    reference: &str,
) -> HypotheticalReport {
    let mut report = HypotheticalReport {
        total_usd: 0.0,
        prompt_usd: 0.0,
        completion_usd: 0.0,
        cache_read_usd: 0.0,
        cache_write_usd: 0.0,
        priced: Vec::new(),
        unpriced: Vec::new(),
        input_tokens: 0,
        completion_tokens: 0,
        reasoning_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        steps: 0,
        reference_model: reference.to_string(),
    };
    for usage in usages {
        report.input_tokens += usage.input;
        report.completion_tokens += usage.completion_tokens();
        report.reasoning_tokens += usage.reasoning;
        report.cache_read_tokens += usage.cache_read;
        report.cache_write_tokens += usage.cache_write;
        report.steps += usage.steps;
        let Some((priced_as, resolution, pricing)) =
            resolve_pricing(&usage.model_id, catalog_json, reference)
        else {
            report.unpriced.push(usage.model_id.clone());
            continue;
        };
        let prompt_usd = usage.input as f64 * pricing.prompt;
        let completion_usd = usage.completion_tokens() as f64 * pricing.completion;
        let cache_read_usd = usage.cache_read as f64 * pricing.cache_read.unwrap_or(pricing.prompt);
        let cache_write_usd =
            usage.cache_write as f64 * pricing.cache_write.unwrap_or(pricing.prompt);
        let total_usd = prompt_usd + completion_usd + cache_read_usd + cache_write_usd;
        report.prompt_usd += prompt_usd;
        report.completion_usd += completion_usd;
        report.cache_read_usd += cache_read_usd;
        report.cache_write_usd += cache_write_usd;
        report.total_usd += total_usd;
        report.priced.push(PricedModel {
            model_id: usage.model_id.clone(),
            priced_as,
            resolution,
            usage: usage.clone(),
            prompt_usd,
            completion_usd,
            cache_read_usd,
            cache_write_usd,
            total_usd,
        });
    }
    report
}

fn fmt_usd(v: f64) -> String {
    format!("${:.6}", v)
}

/// The end-of-run Slack line for a hypothetical-cost report.
pub fn format_slack_line(report: &HypotheticalReport) -> String {
    let mut resolutions: Vec<String> = report
        .priced
        .iter()
        .filter(|p| p.resolution != Resolution::AsIs)
        .map(|p| {
            format!(
                "{} -> {} ({})",
                p.model_id,
                p.priced_as,
                p.resolution.describe()
            )
        })
        .collect();
    if report
        .priced
        .iter()
        .any(|p| p.resolution == Resolution::ReferenceModel)
    {
        resolutions.push(format!("reference model: {}", report.reference_model));
    }
    let mut line = format!(
        "OpenRouter hypothetical cost this run (if free models were not used): {} total \
         (prompt {} + completion {} + cache-read {} + cache-write {}; \
         {} input + {} completion (incl. {} reasoning) + {} cache-read + {} cache-write \
         tokens over {} steps",
        fmt_usd(report.total_usd),
        fmt_usd(report.prompt_usd),
        fmt_usd(report.completion_usd),
        fmt_usd(report.cache_read_usd),
        fmt_usd(report.cache_write_usd),
        report.input_tokens,
        report.completion_tokens,
        report.reasoning_tokens,
        report.cache_read_tokens,
        report.cache_write_tokens,
        report.steps,
    );
    if !resolutions.is_empty() {
        line.push_str("; priced as: ");
        line.push_str(&resolutions.join(", "));
    }
    if !report.unpriced.is_empty() {
        line.push_str(&format!(
            "; unpriced (excluded): {}",
            report.unpriced.join(", ")
        ));
    }
    line.push(')');
    line
}

/// Slack line when the hypothetical cost could not be computed.
pub fn format_unknown_line(reason: &str) -> String {
    format!(
        "OpenRouter hypothetical cost this run (if free models were not used): unknown ({})",
        reason
    )
}

/// Full multi-line report for the standalone subcommand.
pub fn format_full_report(report: &HypotheticalReport) -> String {
    let mut out = format!(
        "hypothetical cost (if free models were not used): {} total\n\
         prompt {} + completion {} + cache-read {} + cache-write {}\n\
         tokens: {} input + {} completion (incl. {} reasoning) + {} cache-read + {} cache-write over {} steps\n\
         reference model: {}",
        fmt_usd(report.total_usd),
        fmt_usd(report.prompt_usd),
        fmt_usd(report.completion_usd),
        fmt_usd(report.cache_read_usd),
        fmt_usd(report.cache_write_usd),
        report.input_tokens,
        report.completion_tokens,
        report.reasoning_tokens,
        report.cache_read_tokens,
        report.cache_write_tokens,
        report.steps,
        report.reference_model,
    );
    for p in &report.priced {
        out.push_str(&format!(
            "\n{} -> {} ({}): {} (prompt {}, completion {}, cache-read {}, cache-write {})",
            p.model_id,
            p.priced_as,
            p.resolution.describe(),
            fmt_usd(p.total_usd),
            fmt_usd(p.prompt_usd),
            fmt_usd(p.completion_usd),
            fmt_usd(p.cache_read_usd),
            fmt_usd(p.cache_write_usd),
        ));
    }
    if !report.unpriced.is_empty() {
        out.push_str(&format!(
            "\nunpriced (excluded): {}",
            report.unpriced.join(", ")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG: &str = r#"{"data":[
{"id":"openrouter/free","pricing":{"prompt":"0","completion":"0"}},
{"id":"openrouter/auto","pricing":{"prompt":"-1","completion":"-1"}},
{"id":"deepseek/deepseek-chat-v3.1","pricing":{"prompt":"0.00000025","completion":"0.00000095","input_cache_read":"0.00000013"}},
{"id":"liquid/lfm-3-1.7b:free","pricing":{"prompt":"0","completion":"0"}},
{"id":"liquid/lfm-3-1.7b","pricing":{"prompt":"0.00000008","completion":"0.0000002","input_cache_read":"0.00000002","input_cache_write":"0.0000001"},"context_length":32768},
{"id":"deepseek/deepseek-v4","pricing":{"prompt":"0.00000015","completion":"0.0000006","input_cache_read":"0.000000003","overrides":{"min_prompt_tokens":100,"prompt":"9.9","completion":"9.9","input_cache_read":"9.9"}}}
]}"#;

    fn usage(model_id: &str) -> ModelUsage {
        ModelUsage {
            model_id: model_id.to_string(),
            steps: 10,
            input: 1_000_000,
            output: 100_000,
            reasoning: 50_000,
            cache_read: 2_000_000,
            cache_write: 400_000,
            ..Default::default()
        }
    }

    #[test]
    fn pricing_for_model_reads_base_rates_and_ignores_overrides() {
        let p = pricing_for_model(CATALOG, "deepseek/deepseek-v4").unwrap();
        assert_eq!(p.prompt, 0.00000015);
        assert_eq!(p.completion, 0.0000006);
        assert_eq!(p.cache_read, Some(0.000000003));
        assert_eq!(p.cache_write, None);
        let missing = pricing_for_model(CATALOG, "nope/nope");
        assert_eq!(missing, None);
    }

    #[test]
    fn pricing_for_model_whitespace_and_bare_numbers() {
        let cat = r#"{"data":[{"id" : "a/b", "pricing" : {"prompt" : 0.000001, "completion":"0.000002"}}]}"#;
        let p = pricing_for_model(cat, "a/b").unwrap();
        assert_eq!(p.prompt, 0.000001);
        assert_eq!(p.completion, 0.000002);
    }

    #[test]
    fn resolve_paid_twin_for_free_variant() {
        let (slug, how, pricing) =
            resolve_pricing("liquid/lfm-3-1.7b:free", CATALOG, DEFAULT_REFERENCE_MODEL).unwrap();
        assert_eq!(slug, "liquid/lfm-3-1.7b");
        assert_eq!(how, Resolution::PaidTwin);
        assert_eq!(pricing.prompt, 0.00000008);
    }

    #[test]
    fn resolve_reference_for_openrouter_free_router() {
        let (slug, how, _) =
            resolve_pricing("openrouter/free", CATALOG, DEFAULT_REFERENCE_MODEL).unwrap();
        assert_eq!(slug, DEFAULT_REFERENCE_MODEL);
        assert_eq!(how, Resolution::ReferenceModel);
    }

    #[test]
    fn resolve_reference_for_minus_one_router_alias() {
        let (slug, how, _) =
            resolve_pricing("openrouter/auto", CATALOG, DEFAULT_REFERENCE_MODEL).unwrap();
        assert_eq!(slug, DEFAULT_REFERENCE_MODEL);
        assert_eq!(how, Resolution::ReferenceModel);
    }

    #[test]
    fn resolve_as_is_for_paid_model_and_none_for_unknown() {
        let (slug, how, _) = resolve_pricing(
            "deepseek/deepseek-chat-v3.1",
            CATALOG,
            DEFAULT_REFERENCE_MODEL,
        )
        .unwrap();
        assert_eq!(slug, "deepseek/deepseek-chat-v3.1");
        assert_eq!(how, Resolution::AsIs);
        // Unknown models are not silently priced as the reference.
        assert_eq!(
            resolve_pricing("acme/unknown-9", CATALOG, DEFAULT_REFERENCE_MODEL),
            None
        );
        // A :free variant whose twin is absent uses the reference.
        let (slug, how, _) =
            resolve_pricing("acme/unknown-9:free", CATALOG, DEFAULT_REFERENCE_MODEL).unwrap();
        assert_eq!(slug, DEFAULT_REFERENCE_MODEL);
        assert_eq!(how, Resolution::ReferenceModel);
        // No usable reference in catalog -> None.
        assert_eq!(
            resolve_pricing("openrouter/free", CATALOG, "acme/missing"),
            None
        );
    }

    #[test]
    fn estimate_cost_math_including_cache_fallback_and_reasoning() {
        // deepseek-v3.1 via reference for openrouter/free:
        // prompt 0.25e-6, completion 0.95e-6, cache-read 0.13e-6,
        // cache-write absent -> prompt rate.
        let report = estimate_cost(
            &[usage("openrouter/free")],
            CATALOG,
            DEFAULT_REFERENCE_MODEL,
        );
        assert_eq!(report.priced.len(), 1);
        assert_eq!(report.unpriced.len(), 0);
        let approx = |a: f64, b: f64| (a - b).abs() < 1e-12;
        assert!(approx(report.prompt_usd, 0.25)); // 1e6 * 0.25e-6
        assert!(approx(report.completion_usd, 150_000.0 * 0.00000095));
        assert!(approx(report.cache_read_usd, 0.26)); // 2e6 * 0.13e-6
        assert!(approx(report.cache_write_usd, 0.10)); // 4e5 * 0.25e-6 (fallback)
        assert!(approx(
            report.total_usd,
            report.prompt_usd
                + report.completion_usd
                + report.cache_read_usd
                + report.cache_write_usd
        ));
        assert_eq!(report.completion_tokens, 150_000);
        assert_eq!(report.reasoning_tokens, 50_000);
        assert_eq!(report.steps, 10);
    }

    #[test]
    fn estimate_cost_unpriced_model_is_excluded_but_counted() {
        let report = estimate_cost(&[usage("acme/unknown-9")], CATALOG, DEFAULT_REFERENCE_MODEL);
        assert_eq!(report.priced.len(), 0);
        assert_eq!(report.unpriced, vec!["acme/unknown-9".to_string()]);
        assert_eq!(report.total_usd, 0.0);
        assert_eq!(report.input_tokens, 1_000_000);
    }

    #[test]
    fn parse_stats_json_models_exact_ints() {
        let json = r#"{"tokens":{"input":999},"models":[
{"model":{"id":"openrouter/free","providerID":"openrouter","variant":"default"},"steps":113,"tokens":{"input":238702,"output":34141,"reasoning":33897,"cache":{"read":10571364,"write":0}},"cost":0},
{"model":{"id":"claude-sonnet-4","providerID":"anthropic","variant":"default"},"steps":3,"tokens":{"input":10,"output":20,"reasoning":30,"cache":{"read":40,"write":50}},"cost":0}
]}"#;
        let usages = parse_stats_json(json).unwrap();
        assert_eq!(usages.len(), 2);
        assert_eq!(usages[0].model_id, "openrouter/free");
        assert_eq!(usages[0].steps, 113);
        assert_eq!(usages[0].cache_read, 10571364);
        assert_eq!(usages[0].completion_tokens(), 34141 + 33897);
        // Bare id gets its provider prepended for catalog lookup.
        assert_eq!(usages[1].model_id, "anthropic/claude-sonnet-4");
        assert_eq!(usages[1].cache_write, 50);
    }

    #[test]
    fn parse_stats_json_missing_models_is_none() {
        assert_eq!(parse_stats_json(r#"{"tokens":{"input":1}}"#), None);
        assert_eq!(parse_stats_json("not json"), None);
        assert_eq!(parse_stats_json(r#"{"models":[]}"#), None);
    }

    #[test]
    fn diff_subtracts_clamps_and_adds_new_models() {
        let before = vec![
            ModelUsage {
                model_id: "a/b".to_string(),
                steps: 10,
                input: 100,
                output: 10,
                reasoning: 0,
                cache_read: 1000,
                cache_write: 0,
            },
            ModelUsage {
                model_id: "gone/model".to_string(),
                steps: 5,
                input: 50,
                ..Default::default()
            },
        ];
        let after = vec![
            ModelUsage {
                model_id: "a/b".to_string(),
                steps: 30,
                input: 250,
                // output went backwards (store reset): clamped to 0
                output: 5,
                reasoning: 7,
                cache_read: 1500,
                cache_write: 0,
            },
            ModelUsage {
                model_id: "new/model".to_string(),
                steps: 2,
                input: 42,
                ..Default::default()
            },
        ];
        let diff = diff_model_usage(&before, &after);
        assert_eq!(diff.len(), 2);
        assert_eq!(diff[0].steps, 20);
        assert_eq!(diff[0].input, 150);
        assert_eq!(diff[0].output, 0);
        assert_eq!(diff[0].reasoning, 7);
        assert_eq!(diff[0].cache_read, 500);
        assert_eq!(diff[1].model_id, "new/model");
        assert_eq!(diff[1].input, 42);
    }

    #[test]
    fn slack_line_names_total_and_resolutions() {
        let report = estimate_cost(
            &[usage("openrouter/free"), usage("liquid/lfm-3-1.7b:free")],
            CATALOG,
            DEFAULT_REFERENCE_MODEL,
        );
        let line = format_slack_line(&report);
        assert!(line.starts_with(
            "OpenRouter hypothetical cost this run (if free models were not used): $"
        ));
        assert!(line.contains("openrouter/free -> deepseek/deepseek-chat-v3.1 (reference model)"));
        assert!(line.contains("liquid/lfm-3-1.7b:free -> liquid/lfm-3-1.7b (paid twin)"));
        assert!(line.contains("reference model: deepseek/deepseek-chat-v3.1"));
        let full = format_full_report(&report);
        assert!(full.contains("hypothetical cost (if free models were not used): $"));
    }

    #[test]
    fn unknown_line_wording() {
        assert_eq!(
            format_unknown_line("could not fetch OpenRouter pricing catalog"),
            "OpenRouter hypothetical cost this run (if free models were not used): unknown \
             (could not fetch OpenRouter pricing catalog)"
        );
    }
}
