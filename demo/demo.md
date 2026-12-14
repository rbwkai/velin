---
title: Notes on Computation
subtitle: From finite automata to the limits of computation
author: Muhammad
date: December 2026
header: Notes on Computation
footer: @rbwkai
toc: true
---

# Reading These Notes

These pages come from one ordinary `.md` file, typeset by velin. You may write **bold**, *italic*, ***both at once***, ~~struck out~~ and ==highlighted== or <mark>marked</mark> text, set H<sub>2</sub>O and the 1<sup>st</sup> case, <u>underline</u> a word, or press <kbd>Ctrl</kbd> + <kbd>S</kbd>. Straight "quotes" become curly, and dashes -- like these -- are set properly.

Links work as you expect: the [Typst project](https://typst.app), a bare address such as https://www.rust-lang.org, a jump to [[#Decidability]], and a wikilink to another note like [[Automata Theory|automata]]. Footnotes are collected at the foot of the page,[^kleene] and tags such as #theory/automata are tinted. %% This Obsidian comment never reaches the PDF. %%

[^kleene]: Kleene proved in 1956 that regular expressions and finite automata describe exactly the same languages.

> [!note]
> A callout without a title takes its name from its type. The notes proper begin below.

# Finite Automata

The simplest model of computation keeps no memory beyond a single *state*. A **deterministic finite automaton** (DFA) consists of:

- a finite set of states $Q$ and an input alphabet $\Sigma$;
- a transition function $\delta \colon Q \times \Sigma \to Q$;
- distinguished states:
  - one start state $q_0 \in Q$,
  - a set of accepting states $F \subseteq Q$.

To decide whether a word is accepted:

1. Begin in the start state $q_0$.
2. Read one symbol at a time, following $\delta$.
3. Accept if, and only if, the final state lies in $F$.

![A DFA accepting words with an odd number of 1s|420](images/dfa.svg)

## The extended transition function

Reading a whole word is the transition function applied symbol by symbol. With the shorthand $\hat\delta$ for the extended function, and $\varepsilon$ for the empty word:

$$
\newcommand{\dhat}{\hat{\delta}}
\dhat(q, w) =
\begin{cases}
q & \text{if } w = \varepsilon, \\
\delta\bigl(\dhat(q, u),\, a\bigr) & \text{if } w = ua.
\end{cases}
\tag{1}
$$

The language of the machine $M$ is then $L(M) = \{\, w \in \Sigma^* : \dhat(q_0, w) \in F \,\}$.

### One matrix per symbol

Each symbol moves the machine from one state to another, so the automaton above can be written as a matrix for each symbol, acting on the states (even, odd):

$$
M_0 = \begin{pmatrix} 1 & 0 \\ 0 & 1 \end{pmatrix},
\qquad
M_1 = \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix}.
$$

Reading a word multiplies the matrices of its symbols; the product is $M_1$ exactly when the word has an odd number of 1s.

#### A note on notation

Capital letters name sets, Greek letters name functions, lower-case letters name symbols and words.

The same machine, as a program:

```python
def accepts(word: str) -> bool:
    """Return True if the word has an odd number of 1s."""
    state = "even"
    for symbol in word:
        if symbol == "1":      # a 0 changes nothing
            state = "odd" if state == "even" else "even"
    return state == "odd"
```

# Regular Languages

A language is *regular* if some finite automaton accepts exactly its words. Stronger machines recognise more languages, as the table shows.

| Language class | Recognised by          | Example                 | Closed under complement |
| :------------- | :--------------------- | :---------------------- | :---------------------: |
| Regular        | Finite automaton       | $a^*b^*$                |           Yes           |
| Context-free   | Pushdown automaton     | $\{a^n b^n : n \ge 0\}$ |           No            |
| Decidable      | Halting Turing machine | $\{a^n b^n c^n\}$       |           Yes           |
| Recognisable   | Turing machine         | the halting problem     |           No            |

> [!abstract] Theorem (Pumping lemma)
> If $L$ is regular, there is a $p \ge 1$ such that every $s \in L$ with $|s| \ge p$ can be written $s = xyz$ where
> $$
> |y| > 0, \quad |xy| \le p, \quad\text{and}\quad xy^iz \in L \text{ for all } i \ge 0.
> $$

> [!tip] Exam habit
> To show a language is **not** regular, let the adversary choose $p$, then *you* choose the string.

For example, $\{a^n b^n\}$ is not regular. Take $s = a^p b^p$: the part $y$ lies inside the block of $a$s, so pumping it once more gives

$$
\begin{aligned}
x y^2 z &= a^{p + |y|}\, b^p \\
        &\notin L, \qquad \text{because } |y| > 0 .
\end{aligned}
$$

A reading list, as tasks:

- [x] Regular languages and finite automata
- [x] The pumping lemma
- [ ] Context-free grammars
- [ ] Turing machines and decidability

<div style="page-break-after: always;"></div>

# Decidability

Some questions have no algorithm at all. The *halting problem* asks whether a given program stops on a given input, and Turing showed that no machine answers it for every program. Such results travel by **reduction**: a problem $A$ reduces to $B$ if a computable function $f$ turns every instance $w$ of $A$ into an instance of $B$ with the same answer,

$$
w \xrightarrow{\ \text{reduce}\ } f(w) \in B \iff w \in A .
$$

So if $B$ were decidable, $A$ would be too; contrapositively, an undecidable $A$ makes $B$ undecidable.

> [!warning] A common slip
> The pumping lemma can never prove that a language *is* regular, and a reduction must run in the right direction.

Among decidable problems we measure cost by how time grows with the input size $n$. Divide-and-conquer sorting, for instance, satisfies

$$
T(n) = 2\,T\!\left(\frac{n}{2}\right) + \Theta(n)
\quad\Longrightarrow\quad
T(n) = \Theta(n \log n).
$$

| Algorithm  | Best case  | Average case | Worst case |
| :--------- | ---------: | -----------: | ---------: |
| Merge sort | $n \log n$ |   $n \log n$ | $n \log n$ |
| Quicksort  | $n \log n$ |   $n \log n$ |      $n^2$ |
| Insertion  |        $n$ |        $n^2$ |      $n^2$ |

The limits are real, and so is the work beyond them:

> We can only see a short distance ahead, but we can see plenty there that needs to be done.
>
> — Alan Turing, 1950

---

That is the whole tour. Write in Markdown, run `velin notes.md`, and read.<br>The rest is typesetting.
