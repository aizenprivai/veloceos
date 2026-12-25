/// Consistent 24-bit ANSI styling using the official VeloceOS AETHER palette.
pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const EGYPTIAN: &str = "\x1b[38;2;27;69;196m";
pub const STONE: &str = "\x1b[38;2;94;122;153m";
pub const SCARLET: &str = "\x1b[38;2;230;46;45m";
pub const SUCCESS: &str = "\x1b[38;2;56;178;142m";
pub const WARNING: &str = "\x1b[38;2;229;169;60m";
pub const TEXT: &str = "\x1b[38;2;238;242;248m";

pub fn header(title: &str) {
    println!("{BOLD}{TEXT}VELOCEOS // {EGYPTIAN}{title}{RESET}");
}

pub fn kv(label: &str, value: &str) {
    println!("  {STONE}{label:<16}{RESET} {TEXT}{value}{RESET}");
}

pub fn ok(msg: &str) {
    println!("  {SUCCESS}✓{RESET} {msg}");
}

pub fn warn(msg: &str) {
    println!("  {WARNING}⚠{RESET} {msg}");
}

pub fn err(msg: &str) {
    eprintln!("  {SCARLET}✗{RESET} {msg}");
}

pub fn swatch(hex: &str, label: &str) {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            println!("  \x1b[48;2;{r};{g};{b}m   {RESET} {TEXT}{hex:<9}{RESET} {STONE}{label}{RESET}");
            return;
        }
    }
    println!("  {TEXT}{hex:<9}{RESET} {STONE}{label}{RESET}");
}
