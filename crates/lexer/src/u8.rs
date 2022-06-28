/// Contains a list of functions used by the lexer to determine various
/// characteristics of a byte while scanning.
pub(crate) trait U8 {
    /// Determines if the given byte is the digit '0'.
    ///
    /// Includes only the following variant:
    ///
    /// - '0' | 48
    fn is_0(&self) -> bool;

    /// Determines if the given byte is an additive symbol.
    ///
    /// Includes the following variants:
    ///
    /// - '+' | 43
    /// - '-' | 45
    fn is_additive(&self) -> bool;

    /// Determines if the given byte is an upper- or lowercase letter.
    ///
    /// Includes the following ranges:
    ///
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    fn is_alphabetic(&self) -> bool;

    /// Determines if the given byte is alphanumeric.
    ///
    /// Includes the following ranges:
    ///
    /// - '0'..='9' | 48..=57
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    fn is_alphanumeric(&self) -> bool;

    /// Determines if the given byte is an ASCII character.
    ///
    /// Includes only the following range:
    ///
    /// - 0..=127
    fn is_ascii(&self) -> bool;

    /// Determines if the given byte is the letter 'B' or 'b'.
    ///
    /// Includes both upper- and lowercase variants:
    ///
    /// - 'B' | 66
    /// - 'b' | 98
    fn is_b(&self) -> bool;

    /// Determines if the given byte is the backslash.
    ///
    /// Includes only the following variant:
    ///
    /// - '\\' | 92
    fn is_backslash(&self) -> bool;

    /// Determines if the given byte is a leading binary digit.
    ///
    /// Includes the following variants:
    ///
    /// - '0' | 48
    /// - '1' | 49
    fn is_binary_head(&self) -> bool;

    /// Determines if the given byte is a trailing binary digit.
    ///
    /// Includes the following variants:
    ///
    /// - '0' | 48
    /// - '1' | 49
    /// - '_' | 95
    fn is_binary_tail(&self) -> bool;

    /// Determines if the given byte is the colon.
    ///
    /// Includes only the following variant:
    ///
    /// - ':' | 58
    fn is_colon(&self) -> bool;

    /// Determines if the given byte is a control character.
    ///
    /// Includes only the following range:
    ///
    /// - 0..=31
    ///
    /// Includes only the following variant:
    ///
    /// - 127
    fn is_control(&self) -> bool;

    /// Determines if the given byte is a leading digit.
    ///
    /// Includes the following range:
    ///
    /// - '0'..='9' | 48..=57
    fn is_digit_head(&self) -> bool;

    /// Determines if the given byte is a trailing digit.
    ///
    /// Includes the following range:
    ///
    /// - '0'..='9' | 48..=57
    ///
    /// Includes the following variant:
    ///
    /// - '_' | 95
    fn is_digit_tail(&self) -> bool;

    /// Determines if the given byte is the double quote.
    ///
    /// Includes only the following variant:
    ///
    /// - '\"' | 34
    fn is_double_quote(&self) -> bool;

    /// Determines if the given byte is the letter 'E' or 'e'.
    ///
    /// Includes both upper- and lowercase variants:
    ///
    /// - 'E' | 69
    /// - 'e' | 101
    fn is_e(&self) -> bool;

    /// Determines if the given byte is the equals sign.
    ///
    /// Includes only the following variant:
    /// - '=' | 61
    fn is_equals(&self) -> bool;

    /// Determines if the given byte is an escape character.
    ///
    /// Includes the following variants:
    ///
    /// - '"' | 34
    /// - '\'' | 39
    /// - '\\' | 92
    /// - 'n' | 110
    /// - 'r' | 114
    /// - 't' | 116
    fn is_escape(&self) -> bool;

    /// Determines if the given byte is the greater than sign.
    ///
    /// Includes only the following variant:
    ///
    /// - '>' | 62
    fn is_greater_than(&self) -> bool;

    /// Determines if the given byte is a leading hexadecimal digit.
    ///
    /// Includes the following ranges:
    ///
    /// - '0'..='9' | 48..=57
    /// - 'A'..='F' | 65..=70
    /// - 'a'..='f' | 97..=102
    fn is_hexadecimal_head(&self) -> bool;

    /// Determines if the given byte is a trailing hexadecimal digit.
    ///
    /// Includes the following ranges:
    ///
    /// - '0'..='9' | 48..=57
    /// - 'A'..='F' | 65..=70
    /// - 'a'..='f' | 97..=102
    ///
    /// Includes the following variant:
    ///
    /// - '_' | 95
    fn is_hexadecimal_tail(&self) -> bool;

    /// Determines if the given byte is an identifier tail character.
    ///
    /// Includes the following ranges:
    ///
    /// - '0'..='9' | 48..=57
    /// - 'A'..='Z' | 65..=90
    /// - 'a'..='z' | 97..=122
    ///
    /// Includes the following variant:
    ///
    /// - '_' | 95
    fn is_identifier_tail(&self) -> bool;

    /// Determines if the given byte is a valid UTF-8 leader byte.
    ///
    /// Includes the following variants:
    ///
    /// - 110xxxxx | 2 bytes
    /// - 1110xxxx | 3 bytes
    /// - 11110xxx | 4 bytes
    fn is_leader_byte(&self) -> bool;

    /// Determines if the given byte is the left brace.
    ///
    /// Includes only the following variant:
    ///
    /// - '{' | 123
    fn is_left_brace(&self) -> bool;

    /// Determines if the given byte is the line feed.
    ///
    /// Includes only the following variant:
    ///
    /// - '\n' | 10
    fn is_line_feed(&self) -> bool;

    /// Determines if the given byte is the minus sign.
    ///
    /// Includes only the following variant:
    ///
    /// - '-' | 45
    fn is_minus(&self) -> bool;

    /// Determines if the given byte is the letter 'O' or 'o'.
    ///
    /// Includes both upper- and lowercase variants:
    ///
    /// - 'O' | 79
    /// - 'o' | 111
    fn is_o(&self) -> bool;

    /// Determines if the given byte is a leading octal digit.
    ///
    /// Includes the following range:
    ///
    /// - '0'..='7' | 48..=55
    fn is_octal_head(&self) -> bool;

    /// Determines if the given byte is a trailing octal digit.
    ///
    /// Includes the following range:
    ///
    /// - '0'..='7' | 48..=55
    ///
    /// Includes the following variant:
    ///
    /// - '_' | 95
    fn is_octal_tail(&self) -> bool;

    /// Determines if the given byte is an operative symbol.
    ///
    /// Includes the following variants:
    ///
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
    fn is_operative(&self) -> bool;

    /// Determines if the given byte is the period.
    ///
    /// Includes only the following variant:
    ///
    /// - '.' | 46
    fn is_period(&self) -> bool;

    /// Determines if the given byte is the plus sign.
    ///
    /// Includes only the following variant:
    ///
    /// - '+' | 43
    fn is_plus(&self) -> bool;

    /// Determines if the given byte is the right brace.
    ///
    /// Includes only the following variant:
    ///
    /// - '}' | 125
    fn is_right_brace(&self) -> bool;

    /// Determines if the given byte is the single quote.
    ///
    /// Includes only the following variant:
    ///
    /// - '\'' | 39
    fn is_single_quote(&self) -> bool;

    /// Determines if the given byte is a valid UTF-8 trailing byte.
    ///
    /// Includes the following variant:
    ///
    /// - 10xxxxxx
    fn is_trailing_byte(&self) -> bool;

    /// Determines if the given byte is the letter 'U' or 'u'.
    ///
    /// Includes both upper- and lowercase variants:
    ///
    /// - 'U' | 85
    /// - 'u' | 117
    fn is_u(&self) -> bool;

    /// Determines if the given byte is whitespace.
    ///
    /// Includes the following variants:
    ///
    /// - '\t' | 9
    /// - '\n' | 10
    /// - '\v' | 11
    /// - '\f' | 12
    /// - '\r' | 13
    /// - ' '  | 32
    fn is_whitespace(&self) -> bool;

    /// Determines if the given byte is the letter 'X' or 'x'.
    ///
    /// Includes both upper- and lowercase variants:
    ///
    /// - 'X' | 88
    /// - 'x' | 120
    fn is_x(&self) -> bool;

    /// Determines the length of a unicode character based on the leader byte.
    ///
    /// The bit sequence in the leader byte corresponds to the following lengths:
    ///
    /// - 110xxxxx | 2 bytes
    /// - 1110xxxx | 3 bytes
    /// - 11110xxx | 4 bytes
    fn unicode_length(&self) -> u8;
}

impl U8 for u8 {
    #[inline(always)]
    fn is_0(&self) -> bool {
        *self == b'0'
    }

    #[inline(always)]
    fn is_additive(&self) -> bool {
        *self == b'+' || *self == b'-'
    }

    #[inline(always)]
    fn is_alphabetic(&self) -> bool {
        *self >= b'a' && *self <= b'z' || *self >= b'A' && *self <= b'Z'
    }

    #[inline(always)]
    fn is_alphanumeric(&self) -> bool {
        *self >= b'a' && *self <= b'z'
            || *self >= b'A' && *self <= b'Z'
            || *self >= b'0' && *self <= b'9'
    }

    #[inline(always)]
    fn is_ascii(&self) -> bool {
        *self <= 128
    }

    #[inline(always)]
    fn is_b(&self) -> bool {
        *self == b'b' || *self == b'B'
    }

    #[inline(always)]
    fn is_backslash(&self) -> bool {
        *self == b'\\'
    }

    #[inline(always)]
    fn is_binary_head(&self) -> bool {
        *self == b'0' || *self == b'1'
    }

    #[inline(always)]
    fn is_binary_tail(&self) -> bool {
        *self == b'0' || *self == b'1' || *self == b'_'
    }

    #[inline(always)]
    fn is_colon(&self) -> bool {
        *self == b':'
    }

    #[inline(always)]
    fn is_control(&self) -> bool {
        *self <= 31 || *self == 127
    }

    #[inline(always)]
    fn is_digit_head(&self) -> bool {
        *self >= b'0' && *self <= b'9'
    }

    #[inline(always)]
    fn is_digit_tail(&self) -> bool {
        *self >= b'0' && *self <= b'9' || *self == b'_'
    }

    #[inline(always)]
    fn is_double_quote(&self) -> bool {
        *self == b'"'
    }

    #[inline(always)]
    fn is_e(&self) -> bool {
        *self == b'e' || *self == b'E'
    }

    #[inline(always)]
    fn is_equals(&self) -> bool {
        *self == b'='
    }

    #[inline(always)]
    fn is_escape(&self) -> bool {
        *self == b'"'
            || *self == b'\''
            || *self == b'\\'
            || *self == b'n'
            || *self == b'r'
            || *self == b't'
    }

    #[inline(always)]
    fn is_greater_than(&self) -> bool {
        *self == b'>'
    }

    #[inline(always)]
    fn is_hexadecimal_head(&self) -> bool {
        *self >= b'0' && *self <= b'9'
            || *self >= b'a' && *self <= b'f'
            || *self >= b'A' && *self <= b'F'
    }

    #[inline(always)]
    fn is_hexadecimal_tail(&self) -> bool {
        *self >= b'0' && *self <= b'9'
            || *self >= b'a' && *self <= b'f'
            || *self >= b'A' && *self <= b'F'
            || *self == b'_'
    }

    #[inline(always)]
    fn is_identifier_tail(&self) -> bool {
        *self >= b'a' && *self <= b'z'
            || *self >= b'A' && *self <= b'Z'
            || *self >= b'0' && *self <= b'9'
            || *self == b'_'
    }

    #[inline(always)]
    fn is_leader_byte(&self) -> bool {
        *self & 0xE0 == 0xC0 || *self & 0xF0 == 0xE0 || *self & 0xF8 == 0xF0
    }

    #[inline(always)]
    fn is_left_brace(&self) -> bool {
        *self == b'{'
    }

    #[inline(always)]
    fn is_line_feed(&self) -> bool {
        *self == 10
    }

    #[inline(always)]
    fn is_minus(&self) -> bool {
        *self == b'-'
    }

    #[inline(always)]
    fn is_o(&self) -> bool {
        *self == b'o' || *self == b'O'
    }

    #[inline(always)]
    fn is_octal_head(&self) -> bool {
        *self >= b'0' && *self <= b'7'
    }

    #[inline(always)]
    fn is_octal_tail(&self) -> bool {
        *self >= b'0' && *self <= b'7' || *self == b'_'
    }

    #[inline(always)]
    fn is_operative(&self) -> bool {
        *self == b'!'
            || *self == b'%'
            || *self == b'&'
            || *self == b'*'
            || *self == b'+'
            || *self == b'-'
            || *self == b'.'
            || *self == b'/'
            || *self == b':'
            || *self == b'<'
            || *self == b'='
            || *self == b'>'
            || *self == b'?'
            || *self == b'^'
            || *self == b'|'
    }

    #[inline(always)]
    fn is_period(&self) -> bool {
        *self == b'.'
    }

    #[inline(always)]
    fn is_plus(&self) -> bool {
        *self == b'+'
    }

    #[inline(always)]
    fn is_right_brace(&self) -> bool {
        *self == b'}'
    }

    #[inline(always)]
    fn is_single_quote(&self) -> bool {
        *self == b'\''
    }

    #[inline(always)]
    fn is_trailing_byte(&self) -> bool {
        *self & 0xC0 == 0x80
    }

    #[inline(always)]
    fn is_u(&self) -> bool {
        *self == b'u' || *self == b'U'
    }

    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self == 32 || *self >= 9 && *self <= 13
    }

    #[inline(always)]
    fn is_x(&self) -> bool {
        *self == b'x' || *self == b'X'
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
