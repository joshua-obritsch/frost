pub(crate) trait U8 {
    fn is_0(&self) -> bool;
    fn is_additive(&self) -> bool;
    fn is_alpha(&self) -> bool;
    fn is_b(&self) -> bool;
    fn is_backslash(&self) -> bool;
    fn is_bin(&self) -> bool;
    fn is_colon(&self) -> bool;
    fn is_digit(&self) -> bool;
    fn is_double_quote(&self) -> bool;
    fn is_e(&self) -> bool;
    fn is_equals(&self) -> bool;
    fn is_greater_than(&self) -> bool;
    fn is_hex(&self) -> bool;
    fn is_identifier(&self) -> bool;
    fn is_leader_byte(&self) -> bool;
    fn is_left_brace(&self) -> bool;
    fn is_minus(&self) -> bool;
    fn is_newline(&self) -> bool;
    fn is_o(&self) -> bool;
    fn is_oct(&self) -> bool;
    fn is_period(&self) -> bool;
    fn is_plus(&self) -> bool;
    fn is_right_brace(&self) -> bool;
    fn is_single_quote(&self) -> bool;
    fn is_symbol(&self) -> bool;
    fn is_trailing_byte(&self) -> bool;
    fn is_u(&self) -> bool;
    fn is_whitespace(&self) -> bool;
    fn is_x(&self) -> bool;
    fn unicode_length(&self) -> u8;
}

impl U8 for u8 {
    /// Determines if the given byte is the digit _0_.
    ///
    /// Includes only the following variant:
    /// - zero | '0' | 48
    ///
    /// Used in box literals.
    ///
    /// Note: _box_ stands for **b**inary, **o**ctal or he**x**adecimal.
    #[inline(always)]
    fn is_0(&self) -> bool {
        *self == 48
    }

    /// Determines if the given byte is an _additive_ symbol.
    ///
    /// Includes the following variants:
    /// - plus  | '+' | 43
    /// - minus | '-' | 45
    ///
    /// Used in numeric literals.
    #[inline(always)]
    fn is_additive(&self) -> bool {
        *self == 43 || *self == 45
    }

    /// Determines if the given byte is a letter.
    ///
    /// Includes the following ranges:
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    ///
    /// Used in numeric literal error handling.
    #[inline(always)]
    fn is_alpha(&self) -> bool {
        *self >= 97 && *self <= 122 || *self >= 65 && *self <= 90
    }

    /// Determines if the given byte is the letter _b_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - uppercase b | 'B' | 66
    /// - lowercase b | 'b' | 98
    ///
    /// Used in binary literals.
    #[inline(always)]
    fn is_b(&self) -> bool {
        *self == 98 || *self == 66
    }

    /// Determines if the given byte is the _backslash_.
    ///
    /// Includes only the following variant:
    /// - backslash | '\'' | 92
    ///
    /// Used as the escape character in character and string literals.
    #[inline(always)]
    fn is_backslash(&self) -> bool {
        *self == 92
    }

    /// Determines if the given byte is a _binary_ digit.
    ///
    /// Includes the following variants:
    /// - zero       | '0' | 48
    /// - one        | '1' | 49
    /// - underscore | '_' | 95
    ///
    /// Used in binary literals. Underscores are permitted.
    #[inline(always)]
    fn is_bin(&self) -> bool {
        *self == 48 || *self == 49 || *self == 95
    }

    /// Determines if the given byte is the _colon_.
    ///
    /// Includes only the following variant:
    /// - colon | ':' | 58
    ///
    /// Used as a built-in operator.
    #[inline(always)]
    fn is_colon(&self) -> bool {
        *self == 58
    }

    /// Determines if the given byte is a _digit_.
    ///
    /// Includes the following range:
    /// - '0'..='9' | 48..=57
    ///
    /// Includes the following variant:
    /// - underscore | '_' | 95
    ///
    /// Used in numeric literals. Underscores are permitted.
    #[inline(always)]
    fn is_digit(&self) -> bool {
        *self >= 48 && *self <= 57 || *self == 95
    }

    /// Determines if the given byte is the _double quote_.
    ///
    /// Includes only the following variant:
    /// - double quote | '"' | 34
    ///
    /// Used as the delimiter for string literals.
    #[inline(always)]
    fn is_double_quote(&self) -> bool {
        *self == 34
    }

    /// Determines if the given byte is the letter _e_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - uppercase e | 'E' | 69
    /// - lowercase e | 'e' | 101
    ///
    /// Used in numeric literals for scientific notation.
    #[inline(always)]
    fn is_e(&self) -> bool {
        *self == 101 || *self == 69
    }

    /// Determines if the given byte is the _equality sign_.
    ///
    /// Includes only the following variant:
    /// - equality sign | '=' | 69
    ///
    /// Used as a built-in operator.
    #[inline(always)]
    fn is_equals(&self) -> bool {
        *self == 61
    }

    /// Determines if the given byte is the _greater than sign_.
    ///
    /// Includes only the following variant:
    /// - greater than sign | '>' | 62
    ///
    /// Used in the built-in arrow symbol.
    #[inline(always)]
    fn is_greater_than(&self) -> bool {
        *self == 62
    }

    /// Determines if the given byte is a _hexadecimal_ digit.
    ///
    /// Includes the following ranges:
    /// - '0'..='9' | 48..=57
    /// - 'A'..='F' | 65..=70
    /// - 'a'..='f' | 97..=102
    ///
    /// Includes the following variant:
    /// - underscore | '_' | 95
    ///
    /// Used in hexadecimal literals. Underscore are permitted.
    #[inline(always)]
    fn is_hex(&self) -> bool {
        *self >= 48 && *self <= 57
            || *self >= 65 && *self <= 70
            || *self >= 97 && *self <= 102
            || *self == 95
    }

    /// Determines if the given byte is valid in an _identifier_.
    ///
    /// Includes the following ranges:
    /// - '0'..='9' | 48..=57
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    ///
    /// Includes the following variant:
    /// - underscore | '_' | 95
    ///
    /// Used only for connecting bytes. Underscores are permitted.
    #[inline(always)]
    fn is_identifier(&self) -> bool {
        *self >= 97 && *self <= 122
            || *self >= 65 && *self <= 90
            || *self >= 48 && *self <= 57
            || *self == 95
    }

    /// Determines if the given byte is a valid UTF-8 _leader byte_.
    ///
    /// Used in character literals containing a UTF-8 character.
    #[inline(always)]
    fn is_leader_byte(&self) -> bool {
        *self & 0xE0 == 0xC0 || *self & 0xF0 == 0xE0 || *self & 0xF8 == 0xF0
    }

    /// Determines if the given byte is the _left curly bracket_.
    ///
    /// Includes only the following variant:
    /// - left curly bracket | '{' | 123
    ///
    /// Used in character literals.
    #[inline(always)]
    fn is_left_brace(&self) -> bool {
        *self == 123
    }

    /// Determines if the given byte is the _minus sign_.
    ///
    /// Includes only the following variant:
    /// - minus | '-' | 45
    ///
    /// Used in line comments.
    #[inline(always)]
    fn is_minus(&self) -> bool {
        *self == 45
    }

    /// Determines if the given byte is the _newline_.
    ///
    /// Includes only the following variant:
    /// - newline | '\n' | 10
    ///
    /// Used in line comments.
    #[inline(always)]
    fn is_newline(&self) -> bool {
        *self == 10
    }

    /// Determines if the given byte is the letter _o_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - uppercase o | 'O' | 79
    /// - lowercase o | 'o' | 111
    ///
    /// Used in octal literals.
    #[inline(always)]
    fn is_o(&self) -> bool {
        *self == 111 || *self == 79
    }

    /// Determines if the given byte is an _octal_ digit.
    ///
    /// Includes the following range:
    /// - '0'..='7' | 48..=55
    ///
    /// Includes the following variant:
    /// - underscore | '_' | 95
    ///
    /// Used in octal literals. Underscores are permitted.
    #[inline(always)]
    fn is_oct(&self) -> bool {
        *self >= 48 && *self <= 55 || *self == 95
    }

    /// Determines if the given byte is the _period_.
    ///
    /// Includes only the following variant:
    /// - period | '.' | 46
    ///
    /// Used in floating-point literals.
    #[inline(always)]
    fn is_period(&self) -> bool {
        *self == 46
    }

    /// Determines if the given byte is the _plus_ symbol.
    ///
    /// Includes only the following variant:
    /// - plus | '+' | 43
    ///
    /// Used in numeric literals.
    #[inline(always)]
    fn is_plus(&self) -> bool {
        *self == 43
    }

    /// Determines if the given byte is the _right curly bracket_.
    ///
    /// Includes only the following variant:
    /// - right curly bracket | '}' | 125
    ///
    /// Used in character literals.
    #[inline(always)]
    fn is_right_brace(&self) -> bool {
        *self == 125
    }

    /// Determines if the given byte is the _single quote_.
    ///
    /// Includes only the following variant:
    /// - single quote | '\'' | 39
    ///
    /// Used as the delimiter for character literals.
    #[inline(always)]
    fn is_single_quote(&self) -> bool {
        *self == 39
    }

    /// Determines if the given byte is a _symbol_.
    #[inline(always)]
    fn is_symbol(&self) -> bool {
        *self == 33
            || *self >= 36 && *self <= 38
            || *self == 43
            || *self == 44
            || *self == 45
            || *self == 47
            || *self == 58
            || *self >= 60 && *self <= 64
            || *self == 94
            || *self == 124
            || *self == 126
    }

    /// Determines if the given byte is a valid UTF-8 _trailing byte_.
    ///
    /// Used in character literals containing a UTF-8 character.
    #[inline(always)]
    fn is_trailing_byte(&self) -> bool {
        *self & 0xC0 == 0x80
    }

    /// Determines if the given byte is the letter _u_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - uppercase u | 'U' | 85
    /// - lowercase u | 'u' | 117
    ///
    /// Used in character literals.
    #[inline(always)]
    fn is_u(&self) -> bool {
        *self == 117 || *self == 85
    }

    /// Determines if the given character is _whitespace_.
    ///
    /// Includes the following variants:
    /// - horizontal tab  | '\t' | 9
    /// - line feed       | '\n' | 10
    /// - vertical tab    | '\v' | 11
    /// - form feed       | '\f' | 12
    /// - carriage return | '\r' | 13
    /// - space           | ' '  | 32
    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self == 32 || *self >= 9 && *self <= 13
    }

    /// Determines if the given character is the letter _x_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - uppercase x | 'X' | 88
    /// - lowercase x | 'x' | 120
    ///
    /// Used in hexadecimal literals.
    #[inline(always)]
    fn is_x(&self) -> bool {
        *self == 120 || *self == 88
    }

    /// Returns the length of a unicode character.
    ///
    /// Used in character literals.
    fn unicode_length(&self) -> u8 {
        if *self & 0xE0 == 0xC0 {
            return 2;
        } else if *self & 0xF0 == 0xE0 {
            return 3;
        } else {
            return 4;
        }
    }
}
