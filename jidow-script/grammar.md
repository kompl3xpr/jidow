# CFG of Expressions


## Source

```
Expr -> Call|Expr8.
Symbol -> ident|Access.

Expr1 -> Atom.
Expr2 -> Access|Expr1.
Expr3 -> Index|Expr2.
Expr4 -> Pow|Expr3.
Expr5 -> MulDivRem|Expr4.
Expr6 -> AddSub|Expr5.
Expr7 -> Logical|Expr6.
Expr8 -> Cmp|Expr7.

MulDivRemOp -> mul|div|rem.
AddSubOp -> add|sub.
LogOp -> land|lor.
CmpOp -> leq|geq|eq|lt|gt.

Atom -> _true_|_false_|num|str|arr|ident|lparen Expr rparen.
Access -> Expr2 access ident.
Index -> Expr3 lbrkt Expr rbrkt.

Pow -> Expr4 pow Expr3.
MulDivRem -> Expr5 MulDivRemOp Expr4.
AddSub -> Expr6 AddSubOp Expr5.
Logical -> Expr7 LogOp Expr6.
Cmp -> Expr8 CmpOp Expr7.

Args -> Args Expr8|Expr8.
Call -> Symbol Args.
```



## Transformed for LL(1)

```
Expr -> Atom Expr_fn.
NonIdent -> _true_|_false_|num|str|arr|lparen Expr rparen.
Atom -> ident|NonIdent.

Symbol -> ident Symbol_1|NonIdent access ident Access_1.
Symbol_1 -> access ident Access_1|.

Expr1 -> Atom.
Expr2 -> Expr1 Access_1.
Expr3 -> Expr2 Index_1.
Expr4 -> Expr3 Pow_1.
Expr5 -> Expr4 MulDivRem_1.
Expr6 -> Expr5 AddSub_1.
Expr7 -> Expr6 Logical_1.
Expr8 -> Expr7 Cmp_1.
Expr_fn -> Expr8 Args_1|Access_1 Index_1 Pow_1 MulDivRem_1 AddSub_1 Logical_1 Cmp_1.

MulDivRemOp -> mul|div|rem.
AddSubOp -> add|sub.
LogOp -> land|lor.
CmpOp -> leq|geq|eq|lt|gt.


Access -> Expr1 access ident Access_1.
Access_1 -> access ident Access_1|.
Index -> Expr2 lbrkt Expr rbrkt Index_1.
Index_1 -> lbrkt Expr rbrkt Index_1|.

Pow -> Expr3 pow Expr3 Pow_1.
Pow_1 -> pow Expr3 Pow_1|.
MulDivRem -> Expr4 MulDivRemOp Expr4 MulDivRem_1.
MulDivRem_1 -> MulDivRemOp Expr4 MulDivRem_1|.
AddSub -> Expr5 AddSubOp Expr5 AddSub_1.
AddSub_1 -> AddSubOp Expr5 AddSub_1|.

Logical -> Expr6 LogOp Expr6 Logical_1.
Logical_1 -> LogOp Expr6 Logical_1|.
Cmp -> Expr7 CmpOp Expr7 Cmp_1.
Cmp_1 -> CmpOp Expr7 Cmp_1|.

Args -> Expr8 Args_1.
Args_1 -> Expr8 Args_1|.
Call -> Symbol Args.
```





# CFG of Statements

## Transformed for LL(1)

```
Stmt -> Block|ForLoop|Cond|WhileLoop|LetBe|SetTo|ExprStmt.
End -> nextln.

LetBe -> _let_ Symbol _be_ Expr End.
SetTo -> _set_ Symbol _to_ Expr End.
ForLoop -> _for_ _each_ ident _in_ Expr _do_ Block.
WhileLoop -> _while_ Expr _do_ Block.
ExprStmt -> Expr End.

Cond -> Cond_1 Cond_2.
Cond_1 -> _if_ Expr _do_ Block.
Cond_3 -> Cond_1 _else_ Cond_3|_do_ Block.
Cond_2 -> _else_ Cond_3|.

Stmts -> Stmt Stmts|.
Block -> l__ Stmts r__.
```
