//! Math conversion: every command here must convert AND typeset.

use velin::math::Converter;

const SUPPORTED: &[&str] = &[
    r"x^\top \mathbf{w}^* \vec{x}^T x^\intercal \mathbb{1} \mathds{1} \mathbbm{1}",
    r"\Sigma^* \varepsilon \sqcup \vdash_M q_0 \vdash^* \lambda \emptyset \varnothing",
    r"\textsc{Sat} \le_p \textsc{3Sat}, \quad \mathsf{P} \ne \mathsf{NP}",
    r"p \land q \lor \lnot r \implies s \iff t \therefore u \because v",
    r"a \preccurlyeq b \succcurlyeq c \nsim d \ncong e \leftrightsquigarrow f \multimap g",
    r"\require{cancel} \widebar{x} \mathnormal{abc} A \dashrightarrow B \restriction C",
    r"\begin{align} a &= b \\[6pt] c &= d \end{align}",
    r"\begin{align*} f(x) &= x & g(x) &= 2x \end{align*}",
    r"\begin{equation} E = mc^2 \end{equation}",
    r"\left[ \begin{array}{cc|c} 1 & 0 & 2 \\ 0 & 1 & 3 \end{array} \right]",
    r"\frac{\partial^2 u}{\partial x^2} + \Delta u \approx \int_{\Omega} \! f \, d\mu",
    r"\text{if \textbf{x} is $n^2$ \& more}",
    r"\mathrm{TP} / (\mathrm{TP} + \mathrm{FP}), \; \operatorname{supp}(A \cup B)",
    r"\sum_{i=1}^k \sum_{x \in C_i} \lVert x - \mu_i \rVert^2",
    r"\DeclareMathOperator*{\amax}{arg\,max} \amax_a Q(s,a)",
    r"\def\half{\tfrac{1}{2}} \half m v^2",
    r"x \not\in A, \; \not\exists y, \; a \not\subset b",
];

fn typesets(typst: &str) {
    velin::engine::render(typst.to_string(), Vec::new()).unwrap_or_else(|e| panic!("{e}\n{typst}"));
}

#[test]
fn supported_commands() {
    for latex in SUPPORTED {
        for display in [true, false] {
            let typst = Converter::default()
                .convert(latex, display)
                .unwrap_or_else(|e| panic!("{e}: {latex}"));
            typesets(&typst);
        }
    }
}

#[test]
fn mistakes_are_reported_not_typeset() {
    for latex in [r"\foo", r"\frac{1}{", r"x}", r"\left( x", r"\begin{pmatrix} 1", r"x_1_2"] {
        assert!(Converter::default().convert(latex, true).is_err(), "{latex}");
    }
}

#[test]
fn macros_carry_over_to_later_equations() {
    let mut converter = Converter::default();
    assert_eq!(converter.convert(r"\newcommand{\R}{\mathbb{R}}", true).unwrap(), "");
    typesets(&converter.convert(r"x \in \R^n", false).unwrap());
}

#[test]
fn deep_nesting_and_endless_macros_do_not_crash() {
    let deep = format!("{}x{}", "x^{".repeat(5000), "}".repeat(5000));
    assert!(Converter::default().convert(&deep, true).is_err());
    assert!(Converter::default().convert(r"\newcommand{\a}{\a} \a", true).is_err());
}
