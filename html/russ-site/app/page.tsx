const RESUME_URL =
  "https://docs.google.com/document/d/1bJp4ZHz4Vj4l6VHJkdm5MBvmL3kXULOExgIcIjsssB4/edit?usp=drive_link";

const SKILLS = [
  "Node.js", "PHP", "SQL", "NoSQL", "HTML", "CSS", "JavaScript", "SASS",
  "Bootstrap", "React", "Python", "AWS", "SQS", "S3", "Redis", "MongoDB",
  "C++", "Java", "Django", "Laravel", "Figma", "Jenkins", "CI/CD",
  "Kubernetes", "DynamoDB", "CloudFront",
];

interface Job {
  title: string;
  company: string;
  location: string;
  dates: string;
  description?: string;
  bullets: string[];
}

const JOBS: Job[] = [
  {
    title: "Senior Software Engineer",
    company: "Credibly",
    location: "Southfield, MI",
    dates: "2025 – Present",
    description:
      "Credibly offers small business loans and has a large Python codebase for its various microservices tied together by one very large API and a legacy PHP application. MySQL and DynamoDB as the primary data stores during the loan approval process. React frontends are used for most new UI work but the legacy PHP UI is still maintained.",
    bullets: [
      "Moved EC2 deploys to Amazon's Kubernetes solution EKS, and moved parts of the codebase off unsupported versions of Python and Ubuntu to versions that receive security updates.",
      "Created more accurate testing environments and added OpenTelemetry instrumentation to current APIs, which helped uncover bugs and make the overall system more robust.",
      "Main work with Python has been improving and adding new third-party API integrations, such as MoneyThumb for bank statement processing and Incode and Persona for identity verification.",
    ],
  },
  {
    title: "Senior Software Engineer",
    company: "ICF",
    location: "Remote — Farmington Hills, MI",
    dates: "2021 – 2025",
    bullets: [
      "Led a team of 4 other developers to maintain and provide enhancements for the Medicare patient assessment processing portal on iQIES.",
      "Frontend uses React and MobX; the API / SQS consumers use Node.js, TypeScript, and PostgreSQL.",
    ],
  },
  {
    title: "Senior Software Engineer",
    company: "Merkle P&LS",
    location: "Southfield, MI",
    dates: "2020 – 2021",
    bullets: [
      "Created temporary promotional websites for Starbucks, Mondelez, Acuvue, and other brands.",
      "Frontend used Vue.js; backend used Node.js and in some cases Perl.",
    ],
  },
  {
    title: "Node.js Developer",
    company: "Livio",
    location: "Royal Oak, MI",
    dates: "2019 – 2020",
    bullets: [
      "Maintained an API used by Ford and other car manufacturers using the SmartDeviceLink / FordSync infotainment system.",
      "The API controls permissions given to apps that come preinstalled on the device; written in Node.js and PostgreSQL.",
      "Also worked on a Django CMS for signup forms for the SmartDeviceLink Consortium.",
    ],
  },
  {
    title: "Web Developer",
    company: "Latcha+Associates",
    location: "Farmington Hills, MI",
    dates: "2017 – 2019",
    bullets: [
      "Migrated a PHP-based website where Audi dealerships could purchase marketing materials and send emails and mailers to one using Node.js and Angular, able to support the needs of Volkswagen as well.",
    ],
  },
  {
    title: "Web Developer",
    company: "Zeamster",
    location: "Farmington Hills, MI",
    dates: "2015 – 2017",
    bullets: [
      "Supported a credit card processing API using YII2/PHP.",
    ],
  },
  {
    title: "Web Developer",
    company: "Interserv",
    location: "Farmington Hills, MI",
    dates: "2014 – 2015",
    bullets: [
      "Worked on a Laravel-based web application selling Blue Cross Blue Shield plans to small businesses.",
    ],
  },
  {
    title: "Developer",
    company: "Epic",
    location: "Madison, WI",
    dates: "2013 – 2014",
    bullets: [
      "Developed new dental estimate features for the EPIC payment processing tools written in Visual Basic 6.",
    ],
  },
];

export default function Home() {
  return (
    <main className="mx-auto w-full max-w-3xl px-6 py-12">
      <header className="border-b border-neutral-300 pb-6">
        <h1 className="text-3xl font-bold">Russell Johnson</h1>
        <p className="mt-1 text-lg text-neutral-600">Senior Software Engineer</p>
        <p className="mt-2 text-sm text-neutral-600">
          248-938-2958 &nbsp;|&nbsp;{" "}
          <a className="text-blue-600 hover:underline" href="mailto:russjohnson09@gmail.com">
            russjohnson09@gmail.com
          </a>{" "}
          &nbsp;|&nbsp;{" "}
          <a
            className="text-blue-600 hover:underline"
            href="https://www.linkedin.com/in/russ-dev"
            target="_blank"
            rel="noopener noreferrer"
          >
            linkedin.com/in/russ-dev
          </a>{" "}
          &nbsp;|&nbsp; Farmington Hills, MI
        </p>
        <a
          href={RESUME_URL}
          target="_blank"
          rel="noopener noreferrer"
          className="mt-3 inline-block text-sm text-blue-600 hover:underline"
        >
          View original Google Doc →
        </a>
      </header>

      <section className="mt-6">
        <h2 className="text-xl font-semibold">Summary</h2>
        <p className="mt-2 text-neutral-800">
          Full stack developer with over 10 years of experience building APIs.
          Involved in every step of the process — converting business
          requirements into developer tasks, coordinating those tasks to
          other developers, and in the implementation itself.
        </p>
        <p className="mt-2 text-neutral-800">
          Experience with Kubernetes along with other tools like
          CloudFormation to produce scalable and maintainable infrastructure.
          Experience writing easily understood and testable code in whatever
          language/framework is required — Node, Python, PHP, React, and Vue.
          Datastores include MySQL, Postgres, and DynamoDB, with Redis for
          caching.
        </p>
      </section>

      <section className="mt-8">
        <h2 className="text-xl font-semibold">Experience</h2>
        <div className="mt-4 space-y-6">
          {JOBS.map((job) => (
            <article key={`${job.company}-${job.dates}`}>
              <div className="flex flex-wrap items-baseline justify-between gap-x-4">
                <h3 className="font-semibold">
                  {job.title} — {job.company}
                </h3>
                <span className="text-sm text-neutral-500">{job.dates}</span>
              </div>
              <p className="text-sm text-neutral-500">{job.location}</p>
              {job.description && (
                <p className="mt-1 text-sm text-neutral-800">{job.description}</p>
              )}
              <ul className="mt-1 list-disc space-y-1 pl-5 text-sm text-neutral-800">
                {job.bullets.map((bullet) => (
                  <li key={bullet}>{bullet}</li>
                ))}
              </ul>
            </article>
          ))}
        </div>
      </section>

      <section className="mt-8">
        <h2 className="text-xl font-semibold">Education</h2>
        <div className="mt-2 flex flex-wrap items-baseline justify-between gap-x-4">
          <p className="font-medium">
            Bachelor of Arts in Mathematics — Grand Valley State University
          </p>
          <span className="text-sm text-neutral-500">2009 – 2013</span>
        </div>
      </section>

      <section className="mt-8 pb-6">
        <h2 className="text-xl font-semibold">Skills</h2>
        <ul className="mt-2 flex flex-wrap gap-2">
          {SKILLS.map((skill) => (
            <li
              key={skill}
              className="rounded-full border border-neutral-300 px-3 py-0.5 text-sm text-neutral-700"
            >
              {skill}
            </li>
          ))}
        </ul>
      </section>
    </main>
  );
}
