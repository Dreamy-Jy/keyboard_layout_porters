// ai generated
use std::collections::BTreeSet;

use scraper::{Html, Selector};

pub fn get_proper_zmk_behaviors() -> BTreeSet<String> {
    let url = "https://zmk.dev/docs/keymaps/behaviors";
    let body = reqwest::blocking::get(url)
        .expect("failed to fetch page")
        .text()
        .expect("failed to read response body");

    let document = Html::parse_document(&body);
    let selector = Selector::parse("table > tbody > tr > td:first-child > code").unwrap();

    let mut behaviors = BTreeSet::new();

    for element in document.select(&selector) {
        behaviors.insert(element.text().collect::<String>());
    }

    behaviors
}

fn main() {
    let behaviors = get_proper_zmk_behaviors();
    println!("{:?}", behaviors);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    /// This tests that the output is equal to the value I first got via manual scripting.
    /// Test failure may not signify incorrect code.
    fn matchs_manual_js() {
        let manual_result = [
            "&kp",
            "&mt",
            "&kt",
            "&sk",
            "&gresc",
            "&caps_word",
            "&key_repeat",
            "&trans",
            "&none",
            "&mo",
            "&lt",
            "&to",
            "&tog",
            "&sl",
            "&mkp",
            "&mmv",
            "&msc",
            "&sys_reset",
            "&bootloader",
            "&bt",
            "&out",
            "&rgb_ug",
            "&bl",
            "&ext_power",
            "&soft_off",
            "&studio_unlock",
        ];
        assert_eq!(get_proper_zmk_behaviors(), manual_result);
    }
}
