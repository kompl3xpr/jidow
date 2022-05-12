# CFG of Expressions


## Source

```
Expr -> Call|Expr9.
Expr1 -> Atom.
Expr2 -> Access|Expr1.
Expr3 -> Index|Expr2.
Expr4 -> NegNot|Expr3.
Expr5 -> Pow|Expr4.
Expr6 -> MulDivRem|Expr5.
Expr7 -> AddSub|Expr6.
Expr8 -> Logical|Expr7.
Expr9 -> Cmp|Expr8.

MulDivRemOp -> mul|div|rem.
NegNotOp -> _not_|double_minus.
AddSubOp -> plus|minus.
LogOp -> land|lor.
CmpOp -> leq|geq|eq|lt|gt.

Arr -> lbrc OptItems rbrc.
OptItems -> Items|.
Items -> Expr comma Items| Expr.

Atom -> _true_|_false_|num|str|Arr|ident|lparen Expr rparen.
Access -> Expr2 access ident.
Index -> Expr3 lbrkt Expr rbrkt.

NegNot -> NegNotOp Expr4.

Pow -> Expr5 pow Expr4.
MulDivRem -> Expr6 MulDivRemOp Expr5.
AddSub -> Expr7 AddSubOp Expr6.
Logical -> Expr8 LogOp Expr7.
Cmp -> Expr9 CmpOp Expr8.

Args -> Args Expr9|Expr9.
Call -> Symbol Args.
Symbol -> ident|Access.
```



## Transformed for LL(1)

```
Expr -> ident Expr_B
      | NotIdent Expr_C
      |NegNot Expr_A.
      
Expr_A -> Pow_1 MulDivRem_1 AddSub_1 Logical_1 Cmp_1.
Expr_B -> Access_1 Expr_D.
Expr_C -> access ident Access_1 Expr_D.
Expr_D -> Args|Index_1 Expr_A.

Args -> Expr9 Args_1.
Args_1 -> Expr9 Args_1|.
Call -> Symbol Args.

NotIdent -> _true_|_false_|num|str|arr|lparen Expr rparen.
Symbol -> ident Access_1 | NotIdent access ident Access_1.

Expr1 -> Atom.
Expr2 -> Expr1 Access_1.
Expr3 -> Expr2 Index_1.
Expr4 -> NegNot|Expr3.
Expr5 -> Expr4 Pow_1.
Expr6 -> Expr5 MulDivRem_1.
Expr7 -> Expr6 AddSub_1.
Expr8 -> Expr7 Logical_1.
Expr9 -> Expr8 Cmp_1.

MulDivRemOp -> mul|div|rem.
NegNotOp -> _not_|double_minus.
AddSubOp -> plus|minus.
LogOp -> land|lor.
CmpOp -> leq|geq|eq|lt|gt.

Arr -> lbrc OptItems rbrc.
OptItems -> Items|.
Items -> Expr Items_1.
Items_1 -> comma Items|.

Atom -> _true_|_false_|num|str|Arr|ident|lparen Expr rparen.
Access -> Expr1 access ident Access_1.
Access_1 -> access ident Access_1|.
Index -> Expr2 lbrkt Expr rbrkt Index_1.
Index_1 -> lbrkt Expr rbrkt Index_1|.
NegNot -> NegNotOp Expr4 .

Pow -> Expr4 pow Expr4 Pow_1.
Pow_1 -> pow Expr4 Pow_1|.
MulDivRem -> Expr5 MulDivRemOp Expr5 MulDivRem_1.
MulDivRem_1 -> MulDivRemOp Expr5 MulDivRem_1|.
AddSub -> Expr6 AddSubOp Expr6 AddSub_1.
AddSub_1 -> AddSubOp Expr6 AddSub_1|.

Logical -> Expr7 LogOp Expr7 Logical_1.
Logical_1 -> LogOp Expr7 Logical_1|.
Cmp -> Expr8 CmpOp Expr8 Cmp_1.
Cmp_1 -> CmpOp Expr8 Cmp_1|.
```






# CFG of Statements

## Transformed for LL(1)

```
Stmt -> Block|ForLoop|Cond|WhileLoop|LetBe|SetTo|ExprStmt|Control|End.
End -> nextln.

Control -> _break_ End | _continue_ End.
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
