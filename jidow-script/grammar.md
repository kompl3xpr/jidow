# CFG of Expressions


## Transformed for LL(1)

```
Expr -> ident Expr_B
   | NotIdent Expr_C
   |NegNot Expr_A.

Expr_A -> Pow_1 MulDivRem_1 AddSub_1 Logical_1 Cmp_1.
Expr_B -> Access_1 Expr_D.
Expr_C -> access ident Access_1 Expr_D.
Expr_D -> Args|Index_1 Expr_A.

Args -> Cmp Args_1.
Args_1 -> Cmp Args_1|.

NotIdent -> _true_|_false_|num|str|Arr|hexcolor|duration|lparen Expr rparen.

Access -> Atom Access_1.
Index -> Access Index_1.
NegNotExpr -> NegNot|Index.
Pow -> NegNotExpr Pow_1.
MulDivRem -> Pow MulDivRem_1.
AddSub -> MulDivRem AddSub_1.
Logical -> AddSub Logical_1.
Cmp -> Logical Cmp_1.

MulDivRemOp -> mul|div|rem.
NegNotOp -> _not_|double_minus.
AddSubOp -> plus|minus.
LogOp -> land|lor.
CmpOp -> leq|geq|eq|lt|gt.


Arr -> lbrc OptItems rbrc.
OptItems -> Items|.
Items -> Expr Items_1.
Items_1 -> comma Items|.

Atom -> _true_|_false_|num|str|Arr|ident|hexcolor|duration|lparen Expr rparen.
Access_1 -> access ident Access_1|.
Index_1 -> lbrkt Expr rbrkt Index_1|.
NegNot -> NegNotOp NegNotExpr .

Pow_1 -> pow NegNotExpr Pow_1|.
MulDivRem_1 -> MulDivRemOp Pow MulDivRem_1|.
AddSub_1 -> AddSubOp MulDivRem AddSub_1|.
Logical_1 -> LogOp AddSub Logical_1|.
Cmp_1 -> CmpOp Logical Cmp_1|.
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
