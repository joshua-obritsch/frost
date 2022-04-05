pub(crate) trait U8 {
    fn is_0(&self) -> bool;
    fn is_additive(&self) -> bool;
    fn is_b(&self) -> bool;
    fn is_backslash(&self) -> bool;
    fn is_bin(&self) -> bool;
    fn is_digit(&self) -> bool;
    fn is_double_quote(&self) -> bool;
    fn is_e(&self) -> bool;
    fn is_hex(&self) -> bool;
    fn is_identifier(&self) -> bool;
    fn is_o(&self) -> bool;
    fn is_oct(&self) -> bool;
    fn is_period(&self) -> bool;
    fn is_plus(&self) -> bool;
    fn is_whitespace(&self) -> bool;
    fn is_x(&self) -> bool;
}

impl U8 for u8 {
    #[inline(always)]
    fn is_0(&self) -> bool {
        *self == 48
    }

    #[inline(always)]
    fn is_additive(&self) -> bool {
        *self == 43 || *self == 45
    }

    fn is_b(&self) -> bool {
        *self == 66 || *self == 98
    }

    #[inline(always)]
    fn is_backslash(&self) -> bool {
        *self == 92
    }

    fn is_bin(&self) -> bool {
        *self == 48 || *self == 49 || *self == 95
    }

    #[inline(always)]
    fn is_digit(&self) -> bool {
        *self >= 48 && *self <= 57 || *self == 95
    }

    #[inline(always)]
    fn is_double_quote(&self) -> bool {
        *self == 34
    }

    #[inline(always)]
    fn is_e(&self) -> bool {
        *self == 69 || *self == 101
    }

    fn is_hex(&self) -> bool {
        *self >= 48 && *self <= 57
            || *self >= 65 && *self <= 70
            || *self >= 97 && *self <= 102
            || *self == 95
    }

    #[inline(always)]
    fn is_identifier(&self) -> bool {
        *self >= 65 && *self <= 90
            || *self >= 97 && *self <= 122
            || *self >= 48 && *self <= 57
            || *self == 95
    }

    fn is_o(&self) -> bool {
        *self == 79 || *self == 111
    }

    fn is_oct(&self) -> bool {
        *self >= 48 && *self <= 55 || *self == 95
    }

    #[inline(always)]
    fn is_period(&self) -> bool {
        *self == 46
    }

    #[inline(always)]
    fn is_plus(&self) -> bool {
        *self == 43
    }

    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self == 32 || *self >= 9 && *self <= 13
    }

    fn is_x(&self) -> bool {
        *self == 88 || *self == 120
    }
}
