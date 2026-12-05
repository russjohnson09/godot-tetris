# Fibonacci Sequence: Historical Origins and Discoveries

This document traces the historical development of the Fibonacci sequence, based on research from mathematical history sources.

---

## Western Introduction (1202 CE)

**Leonardo of Pisa**, also known as **Fibonacci** (1170–c.1240), introduced the sequence to Western European mathematics in his book **"Liber Abaci"** ("Book of Calculation"), published in 1202.

### The Famous Rabbit Problem
Fibonacci posed a deceptively simple problem: *"A certain man put a pair of rabbits in a field as long after each month two pairs are born, and in the months which follow each pair bears a pair..."*

The sequence that emerged from this population model became known as Fibonacci numbers: **1, 1, 2, 3, 5, 8, 13, 21, 34...**

Fibonacci was an Italian mathematician who traveled to North Africa and learned the Hindu-Arabic numeral system (including zero) before introducing it to Europe. His Liber Abaci was the first European work to apply this decimal system.

---

## Chinese Discovery (~1261 CE)

**Yang Hui** (c. 1238–1298), a Chinese mathematician from the Southern Song dynasty, independently discovered patterns related to the Fibonacci sequence in his work **"Hsiang-chieh chiuchang suan-fa"** ("Detailed Analysis of the Mathematical Rules in the Nine Chapters"), published around 1261.

Yang Hui documented these patterns as properties of what would later be known as **Pascal's Triangle**. While he discovered similar combinatorial patterns independently, his work came nearly 60 years after Fibonacci's Liber Abaci.

The Chinese mathematician used triangular arrays to study binomial coefficients and related recursive relationships—a mathematical structure that converges into the same sequence.

---

## Earlier Discoveries in Other Civilizations

### India
- The Hindu-Arabic numeral system (including zero) had been developed centuries before it reached Europe through Islamic scholars
- Indian mathematicians studied combinatorial patterns and recursive number sequences
- Pingala documented binary patterns and counting methods around the 4th century BCE

### Persia/Islamic World
- Al-Karaji and other Persian mathematicians explored combinatorial mathematics in the centuries before 1200 CE
- These scholars translated and preserved Indian mathematical knowledge
- They transmitted numerical concepts that eventually reached Europe through Fibonacci's travels

---

## Modern Recognition

### The Golden Ratio Connection
As you compute more Fibonacci numbers, the ratio of consecutive terms approaches the **golden ratio (φ ≈ 1.618)**:

```
F(n+1)/F(n) → φ as n → ∞
```

This approximation becomes remarkably accurate for n > 50, making the sequence's appearance in nature and art scientifically significant.

### Natural Occurrences
The Fibonacci sequence appears extensively in nature:
- Spiral patterns in nautilus shells
- Petal arrangements in flowers (phyllotaxis)
- Seed spirals in pinecones and sunflowers
- Branching patterns in plants
- Galaxy formations

---

## Key Technical Fact

**F(93) = 12,200,160,415,121,876,738** is the largest Fibonacci number that fits within a **u64** (unsigned 64-bit integer). The next value, F(94), overflows.

This has practical implications for implementing safe arithmetic in programming languages—your `fibonacci_lib` correctly uses `checked_add().unwrap_or(u64::MAX)` to handle this overflow case.

---

## Applications and Significance

- **Computer Science**: Algorithm analysis and complexity theory
- **Biology**: Understanding natural growth patterns
- **Art & Architecture**: Design proportions (golden ratio)
- **Finance**: Mathematical modeling
- **Cryptography**: Number-theoretic applications

---

*Sources:*

1. **mathshistory.st-andrews.ac.uk** - University of St Andrews' History of Mathematics resources
   - [Fibonacci sequence page](https://mathshistory.st-andrews.ac.uk/Publications/fibonacci.pdf)
   - [Yang Hui biography](https://mathshistory.st-andrews.ac.uk/Biographies/Yang_Hui/)

2. **Encyclopedia.com** - Science encyclopedia entries on Fibonacci sequence and applications
   - [Fibonacci Sequence entry](https://encyclopedia.com/science/encyclopedias-almanacs-transcripts-and-maps/fibonacci-sequence)

3. **Wikipedia** - Comprehensive references on Leonardo of Pisa, Yang Hui, and mathematical history
   - [Leonardo of Pisa page](https://en.wikipedia.org/wiki/Leonardo_of_Pisa)
   - [Yang Hui page](https://en.wikipedia.org/wiki/Yang_Hui)

4. **Britannica** - Biographical information on Fibonacci and Yang Hui
   - [Fibonacci biography](https://britannica.com/biography/Fibonacci)
   - [Yang Hui biography](https://www.britannica.com/biography/Yang-Hui)

5. **Stack Overflow** - Technical details about u64 Fibonacci number limits and overflow
   - [Fibonacci sequence going wrong for large numbers](https://stackoverflow.com/questions/27092434/fibonacci-sequence-going-wrong-for-large-numbers)
   - [Iterating through the Fibonacci sequence](https://stackoverflow.com/questions/39802009/iterating-through-the-fibonacci-sequence)

6. **Reddit r/programming** - Programming discussions on Fibonacci limits and overflow handling

6. **Everyday Concepts** - Educational content on Fibonacci numbers and mathematics
   - [Fibonacci Numbers overview](https://everydayconcepts.io/fibonacci-numbers)
