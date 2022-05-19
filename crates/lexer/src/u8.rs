/// Contains a list of functions used by the lexer to determine various
/// characteristics of the scanned bytes.
pub(crate) trait U8 {
    /// Determines if the given byte is the digit _'0'_.
    ///
    /// Includes only the following variant:
    /// - '0' | 48
    ///
    /// Used to analyze the prefix of box literals.
    ///
    /// Note: _box_ stands for **b**inary, **o**ctal or he**x**adecimal.
    fn is_0(&self) -> bool;

    /// Determines if the given byte is an _additive symbol_.
    ///
    /// Includes the following variants:
    /// - '+' | 43
    /// - '-' | 45
    ///
    /// Used to analyze both integer and floating-point literals.
    fn is_additive(&self) -> bool;

    /// Determines if the given byte is an upper- or lowercase _letter_.
    ///
    /// Includes the following ranges:
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    ///
    /// Used to analyze both integer and floating-point literals.
    fn is_alphabetic(&self) -> bool;

    /// Determines if the given byte is the letter _'B'_ or _'b'_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - 'B' | 66
    /// - 'b' | 98
    ///
    /// Used to analyze the prefix of binary literals.
    fn is_b(&self) -> bool;

    /// Determines if the given byte is the _backslash_.
    ///
    /// Includes only the following variant:
    /// - '\\' | 92
    ///
    /// Used to analyze an escape sequence in character literals.
    fn is_backslash(&self) -> bool;

    /// Determines if the given byte is a valid _binary digit_.
    ///
    /// Includes the following variants:
    /// - '0' | 48
    /// - '1' | 49
    /// - '_' | 95
    ///
    /// Used to analyze the root of binary literals.
    /// Underscores are permitted.
    fn is_binary(&self) -> bool;

    /// Determines if the given byte is the _colon_.
    ///
    /// Includes only the following variant:
    /// - ':' | 58
    ///
    /// Used as a reserved symbol and in custom operators.
    fn is_colon(&self) -> bool;

    /// Determines if the given byte is an _operative symbol_.
    ///
    /// Includes the following variants:
    /// - '!' | 33
    /// - '%' | 37
    /// - '&' | 38
    /// - '*' | 42
    /// - '+' | 43
    /// - '-' | 45
    /// - '.' | 46
    /// - '/' | 47
    /// - ':' | 58
    /// - '<' | 60
    /// - '=' | 61
    /// - '>' | 62
    /// - '?' | 63
    /// - '^' | 94
    /// - '|' | 124
    ///
    /// Used in custom operators.
    ///
    /// Note: _'.'_, _':'_ and _'='_ are also used as reserved symbols.
    fn is_operative(&self) -> bool;

    /// Determines if the given byte is a _digit_.
    ///
    /// Includes the following range:
    /// - '0'..='9' | 48..=57
    ///
    /// Includes the following variant:
    /// - '_' | 95
    ///
    /// Used to analyze both integer and floating-point literals.
    /// Underscores are permitted.
    fn is_digit(&self) -> bool;

    /// Determines if the given byte is the _double quote_.
    ///
    /// Includes only the following variant:
    /// - '\"' | 34
    ///
    /// Used to analyze string literals.
    fn is_double_quote(&self) -> bool;

    /// Determines if the given byte is the letter _'E'_ or _'e'_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - 'E' | 69
    /// - 'e' | 101
    ///
    /// Used to analyze both integer and floating-point literals.
    fn is_e(&self) -> bool;

    /// Determines if the given byte is the _equals sign_.
    ///
    /// Includes only the following variant:
    /// - '=' | 61
    ///
    /// Used as a reserved symbol and in custom operators.
    fn is_equals_sign(&self) -> bool;

    /// Determines if the given byte is a valid _escape character_.
    ///
    /// Includes the following variants:
    /// - '"' | 34
    /// - '\'' | 39
    /// - '\\' | 92
    /// - 'n' | 110
    /// - 'r' | 114
    /// - 't' | 116
    /// - 'u' | 117
    ///
    /// Used in character literals.
    fn is_escape_character(&self) -> bool;

    /// Determines if the given byte is the _greater than_ sign.
    ///
    /// Includes only the following variant:
    /// - '>' | 62
    ///
    /// Used in the function arrow and in custom operators.
    fn is_greater_than(&self) -> bool;

    /// Determines if the given byte is a _hexadecimal_ digit.
    ///
    /// Includes the following ranges:
    /// - '0'..='9' | 48..=57
    /// - 'A'..='F' | 65..=70
    /// - 'a'..='f' | 97..=102
    ///
    /// Includes the following variant:
    /// - '_' | 95
    ///
    /// Used in hexadecimal literals.
    /// Underscore are permitted.
    fn is_hexadecimal(&self) -> bool;

    /// Determines if the given byte is an _identifier tail_.
    ///
    /// Includes the following ranges:
    /// - '0'..='9' | 48..=57
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    ///
    /// Includes the following variant:
    /// - '_' | 95
    ///
    /// Used only for trailing bytes in an identifier.
    /// Underscores are permitted.
    fn is_identifier_tail(&self) -> bool;

    /// Determines if the given byte is a valid UTF-8 _leader byte_.
    ///
    /// Includes the following variants:
    /// - 110xxxxx | 2 bytes
    /// - 1110xxxx | 3 bytes
    /// - 11110xxx | 4 bytes
    ///
    /// Used in character literals containing a UTF-8 character.
    fn is_leader_byte(&self) -> bool;

    /// Determines if the given byte is the _left brace_.
    ///
    /// Includes only the following variant:
    /// - '{' | 123
    ///
    /// Used in character literals and multiline comments.
    fn is_left_brace(&self) -> bool;

    /// Determines if the given byte is the _line feed_.
    ///
    /// Includes only the following variant:
    /// - '\n' | 10
    ///
    /// Used in single-line comments.
    fn is_line_feed(&self) -> bool;

    /// Determines if the given byte is the _minus sign_.
    ///
    /// Includes only the following variant:
    /// - '-' | 45
    ///
    /// Used as the delimiter for single-line and multiline comments.
    /// Used in the arrow operator and in custom operators.
    fn is_minus(&self) -> bool;

    /// Determines if the given byte is the letter _'O'_ or _'o'_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - 'O' | 79
    /// - 'o' | 111
    ///
    /// Used in the prefix of octal literals.
    fn is_o(&self) -> bool;

    /// Determines if the given byte is an _octal_ digit.
    ///
    /// Includes the following range:
    /// - '0'..='7' | 48..=55
    ///
    /// Includes the following variant:
    /// - '_' | 95
    ///
    /// Used in octal literals.
    /// Underscores are permitted.
    fn is_octal(&self) -> bool;

    /// Determines if the given byte is the _period_.
    ///
    /// Includes only the following variant:
    /// - '.' | 46
    ///
    /// Used in floating-point literals.
    fn is_period(&self) -> bool;

    /// Determines if the given byte is the _plus_ sign.
    ///
    /// Includes only the following variant:
    /// - '+' | 43
    ///
    /// Used in both integer and floating-point literals.
    fn is_plus(&self) -> bool;

    /// Determines if the given byte is the _right brace_.
    ///
    /// Includes only the following variant:
    /// - '}' | 125
    ///
    /// Used in character literals and multiline comments.
    fn is_right_brace(&self) -> bool;

    /// Determines if the given byte is the _single quote_.
    ///
    /// Includes only the following variant:
    /// - '\'' | 39
    ///
    /// Used as the delimiter for character literals.
    fn is_single_quote(&self) -> bool;

    /// Determines if the given byte is a valid UTF-8 _trailing byte_.
    ///
    /// Includes the following variant:
    /// - 10xxxxxx
    ///
    /// Used in character literals containing a UTF-8 character.
    fn is_trailing_byte(&self) -> bool;

    /// Determines if the given byte is the letter _'U'_ or _'u'_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - 'U' | 85
    /// - 'u' | 117
    ///
    /// Used in character literals for unicode escape sequences.
    fn is_u(&self) -> bool;

    /// Determines if the given character is _whitespace_.
    ///
    /// Includes the following variants:
    /// - '\t' | 9
    /// - '\n' | 10
    /// - '\v' | 11
    /// - '\f' | 12
    /// - '\r' | 13
    /// - ' '  | 32
    fn is_whitespace(&self) -> bool;

    /// Determines if the given character is the letter _'X'_ or _'x'_.
    ///
    /// Includes both upper- and lowercase variants:
    /// - 'X' | 88
    /// - 'x' | 120
    ///
    /// Used in the prefix of hexadecimal literals.
    fn is_x(&self) -> bool;

    /// Returns the length of a unicode character based on the leader byte.
    ///
    /// Used in character literals.
    fn unicode_length(&self) -> u8;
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

    #[inline(always)]
    fn is_alphabetic(&self) -> bool {
        *self >= 97 && *self <= 122 || *self >= 65 && *self <= 90
    }

    #[inline(always)]
    fn is_b(&self) -> bool {
        *self == 98 || *self == 66
    }

    #[inline(always)]
    fn is_backslash(&self) -> bool {
        *self == 92
    }

    #[inline(always)]
    fn is_binary(&self) -> bool {
        *self == 48 || *self == 49 || *self == 95
    }

    #[inline(always)]
    fn is_colon(&self) -> bool {
        *self == 58
    }

    #[inline(always)]
    fn is_operative(&self) -> bool {
        *self == 33
            || *self == 37
            || *self == 38
            || *self == 42
            || *self == 43
            || *self >= 45 && *self <= 47
            || *self == 58
            || *self >= 60 && *self <= 63
            || *self == 94
            || *self == 124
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
        *self == 101 || *self == 69
    }

    #[inline(always)]
    fn is_equals_sign(&self) -> bool {
        *self == 61
    }

    #[inline(always)]
    fn is_escape_character(&self) -> bool {
        *self == 34
            || *self == 39
            || *self == 92
            || *self == 110
            || *self == 114
            || *self == 116
            || *self == 117
    }

    #[inline(always)]
    fn is_greater_than(&self) -> bool {
        *self == 62
    }

    #[inline(always)]
    fn is_hexadecimal(&self) -> bool {
        *self >= 48 && *self <= 57
            || *self >= 65 && *self <= 70
            || *self >= 97 && *self <= 102
            || *self == 95
    }

    #[inline(always)]
    fn is_identifier_tail(&self) -> bool {
        *self >= 97 && *self <= 122
            || *self >= 65 && *self <= 90
            || *self >= 48 && *self <= 57
            || *self == 95
    }

    #[inline(always)]
    fn is_leader_byte(&self) -> bool {
        *self & 0xE0 == 0xC0 || *self & 0xF0 == 0xE0 || *self & 0xF8 == 0xF0
    }

    #[inline(always)]
    fn is_left_brace(&self) -> bool {
        *self == 123
    }

    #[inline(always)]
    fn is_line_feed(&self) -> bool {
        *self == 10
    }

    #[inline(always)]
    fn is_minus(&self) -> bool {
        *self == 45
    }

    #[inline(always)]
    fn is_o(&self) -> bool {
        *self == 111 || *self == 79
    }

    #[inline(always)]
    fn is_octal(&self) -> bool {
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
    fn is_right_brace(&self) -> bool {
        *self == 125
    }

    #[inline(always)]
    fn is_single_quote(&self) -> bool {
        *self == 39
    }

    #[inline(always)]
    fn is_trailing_byte(&self) -> bool {
        *self & 0xC0 == 0x80
    }

    #[inline(always)]
    fn is_u(&self) -> bool {
        *self == 117 || *self == 85
    }

    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self == 32 || *self >= 9 && *self <= 13
    }

    #[inline(always)]
    fn is_x(&self) -> bool {
        *self == 120 || *self == 88
    }

    fn unicode_length(&self) -> u8 {
        if *self & 0xE0 == 0xC0 {
            return 2;
        } else if *self & 0xF0 == 0xE0 {
            return 3;
        }

        return 4;
    }
}

/// Contains a list of functions that transform raw bytes into other data types.
pub(crate) trait RefArrayU8 {
    /// Transforms the byte string into a hexadecimal value.
    ///
    /// Assumes the byte string is already valid hexadecimal.
    fn to_hex(&self) -> i64;

    /// Transforms the byte string into a string slice.
    ///
    /// Assumes the byte string is valid UTF-8.
    fn to_string(&self) -> &str;
}

impl RefArrayU8 for &[u8] {
    fn to_hex(&self) -> i64 {
        // Initializes hexadecimal result to 0.
        let mut result: i64 = 0;

        // Reverses and enumerates over byte string.
        for (i, byte) in self.iter().rev().enumerate() {
            // Retrieves hexadecimal value.
            let value = match byte {
                48..=57 => byte - 48,
                65..=70 => byte - 55,
                97..=102 => byte - 87,
                _ => unreachable!(),
            };

            // Adds value to result.
            result += (16 as i64).pow(i as u32) * (value as i64);
        }

        result
    }

    #[inline(always)]
    fn to_string(&self) -> &str {
        std::str::from_utf8(*self).unwrap()
    }
}
