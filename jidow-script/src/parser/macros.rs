#[macro_export]
macro_rules! grammar {
    ($name: ident : $ty: ty => let [$($pat: tt)*] in [$($args: ident)*] return $out: block) => {
        #[allow(unused)]
        pub fn $name(tokens: $crate::parser::TokenStream) -> $crate::parser::ParseResult<$ty> {
            let mut p = $crate::combine!([] $($pat)*);
            p.map(|$crate::nested_tuple![[] $($args)*]| $out).parse(tokens)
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
        $crate::combine!([$crate::parser::basic::KeywordP($x).c()] $($other)*)
    };
    ([] .$x:ident $($other:tt)*) => {
        $crate::combine!([$crate::parser::basic::PunctP($x).c()] $($other)*)
    };
    ([] [$x:expr] $($other:tt)*) => {
        $crate::combine!([$crate::parser::basic::Return($x).c()] $($other)*)
    };
    ([] $x:ident $($other:tt)*) => {
        $crate::combine!([$x.c()] $($other)*)
    };

    ([$($out:tt)*] @$x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::basic::KeywordP($x)] $($other)*)
    };
    ([$($out:tt)*] .$x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::basic::PunctP($x)] $($other)*)
    };
    ([$($out:tt)*] [$x:expr] $($other:tt)*) => {
        $crate::combine!([$($out)* $crate::parser::basic::Return($x)] $($other)*)
    };
    ([$($out:tt)*] $x:ident $($other:tt)*) => {
        $crate::combine!([$($out)* $x] $($other)*)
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
        $crate::combine!([$($out)*.c() .map($f)] $($other)*)
    };
    ([$($out:tt)*] <m> |$arg:tt| $body:block $($other:tt)*) => {
        $crate::combine!([$($out)*.c() .map(|$arg| $body)] $($other)*)
    };
    ([$($out:tt)*] ($($block: tt)*) $($other:tt)*) => {{
        let inner = $crate::combine!([] $($block)*);
        $crate::combine!([$($out)* inner] $($other)*)
    }};
}
