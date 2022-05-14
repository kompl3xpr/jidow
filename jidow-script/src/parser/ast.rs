use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Stmt {
    Block(Vec<Stmt>),
    ForLoop {
        item: String,
        iterable: Box<Expr>,
        body: Box<Stmt>,
    },
    Condition {
        arms: Vec<(Expr, Stmt)>,
        other: Option<Box<Stmt>>,
    },
    WhileLoop {
        cond: Box<Expr>,
        body: Box<Stmt>,
    },
    LetBe(Box<Expr>, Box<Expr>),
    SetTo(Box<Expr>, Box<Expr>),
    ExprStmt(Box<Expr>),
    Break,
    Continue,
    None,
}

#[derive(Debug, Clone)]
pub enum Expr {
    HexColor(u32),
    Duration(Duration),

    LitInt(u32),
    LitFloat(f64),
    LitStr(String),
    LitArr(Vec<Expr>),
    Var(String),

    True,
    False,

    Neg(Box<Expr>),
    Not(Box<Expr>),

    Access(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),

    Pow(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Rem(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),

    Lt(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Leq(Box<Expr>, Box<Expr>),
    Geq(Box<Expr>, Box<Expr>),

    Call(Box<Expr>, Vec<Expr>),
}
