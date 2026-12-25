/// Safe, lightweight arithmetic expression evaluator for the Veloce Command Palette.
/// Supports `+`, `-`, `*`, `/`, `%`, parentheses, unary minus, and decimals.
/// Returns `None` if the input is not a valid arithmetic expression.
pub fn evaluate_math(expr: &str) -> Option<f64> {
    let s = expr.trim();
    if s.is_empty() || !s.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    // Require at least one operator so plain numbers like "2026" don't hijack app search
    if !s.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '%' | '(')) {
        return None;
    }
    let tokens = tokenize(s)?;
    let mut pos = 0;
    let val = parse_expr(&tokens, &mut pos)?;
    if pos == tokens.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Option<Vec<Tok>> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut dots = 0;
            while i < bytes.len() && ((bytes[i] as char).is_ascii_digit() || bytes[i] == b'.') {
                if bytes[i] == b'.' {
                    dots += 1;
                }
                i += 1;
            }
            if dots > 1 {
                return None;
            }
            let num: f64 = s[start..i].parse().ok()?;
            out.push(Tok::Num(num));
            continue;
        }
        let tok = match c {
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '*' => Tok::Star,
            '/' => Tok::Slash,
            '%' => Tok::Percent,
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            _ => return None,
        };
        out.push(tok);
        i += 1;
    }
    Some(out)
}

fn parse_expr(tokens: &[Tok], pos: &mut usize) -> Option<f64> {
    let mut left = parse_term(tokens, pos)?;
    while *pos < tokens.len() {
        match tokens[*pos] {
            Tok::Plus => {
                *pos += 1;
                left += parse_term(tokens, pos)?;
            }
            Tok::Minus => {
                *pos += 1;
                left -= parse_term(tokens, pos)?;
            }
            _ => break,
        }
    }
    Some(left)
}

fn parse_term(tokens: &[Tok], pos: &mut usize) -> Option<f64> {
    let mut left = parse_unary(tokens, pos)?;
    while *pos < tokens.len() {
        match tokens[*pos] {
            Tok::Star => {
                *pos += 1;
                left *= parse_unary(tokens, pos)?;
            }
            Tok::Slash => {
                *pos += 1;
                let rhs = parse_unary(tokens, pos)?;
                if rhs == 0.0 {
                    return None;
                }
                left /= rhs;
            }
            Tok::Percent => {
                *pos += 1;
                let rhs = parse_unary(tokens, pos)?;
                if rhs == 0.0 {
                    return None;
                }
                left %= rhs;
            }
            _ => break,
        }
    }
    Some(left)
}

fn parse_unary(tokens: &[Tok], pos: &mut usize) -> Option<f64> {
    if *pos < tokens.len() && tokens[*pos] == Tok::Minus {
        *pos += 1;
        return Some(-parse_unary(tokens, pos)?);
    }
    if *pos < tokens.len() && tokens[*pos] == Tok::Plus {
        *pos += 1;
        return parse_unary(tokens, pos);
    }
    parse_primary(tokens, pos)
}

fn parse_primary(tokens: &[Tok], pos: &mut usize) -> Option<f64> {
    if *pos >= tokens.len() {
        return None;
    }
    match tokens[*pos] {
        Tok::Num(v) => {
            *pos += 1;
            Some(v)
        }
        Tok::LParen => {
            *pos += 1;
            let v = parse_expr(tokens, pos)?;
            if *pos < tokens.len() && tokens[*pos] == Tok::RParen {
                *pos += 1;
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    }
}
