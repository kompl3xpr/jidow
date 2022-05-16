#[macro_export]
macro_rules! grammar {
    ($name: ident : $ty: ty => let [$($cmb: tt)*] in [$($args: ident)*] return $out: block) => {
        #[allow(unused)]
        pub fn $name<'t>(
            tokens: $crate::parser::Tokens<'t>,
            ctx: &mut $crate::parser::Context,
        ) -> $crate::parser::MaybeParsed<'t, $ty> {
            let mut p = $crate::combine!([] $($cmb)*);
            p.map(|$crate::nested_tuple![[] $($args)*]| $out).parse(tokens, ctx)
        }
    };
}

#[macro_export]
macro_rules! nested_tuple {
    ([$($out:tt)*]) => {
        $($out)*
    };
    ([] $x: tt $($xs: ident)*) => {
        $crate::nested_tuple!([mut $x] $($xs)*)
    };
    ([$($out:tt)*] $x: ident $($xs: tt)*) => {
        $crate::nested_tuple!([($($out)*, mut $x)] $($xs)*)
    }
}

#[macro_export]
macro_rules! combine {
    ([$($out:tt)*]) => {
        $($out)*
    };

    ([] @$x:ident $($other:tt)*) => {
        $crate::combine!([$crate::parser::base::KeywordP($x).c()] $($other)*)
    };
    ([] .$x:ident $($other:tt)*) => {
        $crate::combine!([$crate::parser::base::PunctP($x).c()] $($other)*)
    };
    ([] [$x:expr] $($other:tt)*) => {
        $crate::combine!([$crate::parser::base::Return($x).c()] $($other)*)
    };
    ([] $x:ident $($other:tt)*) => {
        $crate::combine!([$x.c()] $($other)*)
    };

    ([$($out:tt)*] @$x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::base::KeywordP($x).c()] $($other)*)
    };
    ([$($out:tt)*] .$x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::base::PunctP($x).c()] $($other)*)
    };
    ([$($out:tt)*] [$x:expr] $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::base::Return($x).c()] $($other)*)
    };
    ([$($out:tt)*] $x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $x.c()] $($other)*)
    };

    ([$($out:tt)*] >> $($other:tt)*) => {
        $crate::combine!([$($out)* ^] $($other)*)
    };
    ([$($out:tt)*] & $($other:tt)*) => {
        $crate::combine!([$($out)* &] $($other)*)
    };
    ([$($out:tt)*] | $($other:tt)*) => {
        $crate::combine!([$($out)* |] $($other)*)
    };
    ([$($out:tt)*] << $($other:tt)*) => {
        $crate::combine!([$($out)*.c() <<] $($other)*)
    };
    ([$($out:tt)*] <m> $f:ident $($other:tt)*) => {
        $crate::combine!([$($out)*.map($f)] $($other)*)
    };
    ([$($out:tt)*] <m> |$($args: ident)*| $body:block $($other:tt)*) => {
        $crate::combine!([$($out)*.map(|$crate::nested_tuple![[] $($args)*]| $body)] $($other)*)
    };
    ([$($out:tt)*] ($($block: tt)*) $($other:tt)*) => {{
        let inner = $crate::combine!([] $($block)*);
        $crate::combine!([$($out)* inner] $($other)*)
    }};
}
