use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use scraper::{Html, Selector};

use super::client::BcvError;

pub const SUPPORTED: [(&str, &str); 5] = [
    ("USD", "dolar"),
    ("EUR", "euro"),
    ("CNY", "yuan"),
    ("TRY", "lira"),
    ("RUB", "rublo"),
];

pub struct ParsedRate {
    pub currency_code: &'static str,
    pub rate: Decimal,
}

pub struct ParsedPage {
    pub rate_date: Date,
    pub rates: Vec<ParsedRate>,
    pub missing: Vec<&'static str>,
}

pub fn parse(html: &str) -> Result<ParsedPage, BcvError> {
    let document = Html::parse_document(html);

    let date_selector = Selector::parse("span.date-display-single[property=\"dc:date\"]")
        .map_err(|error| BcvError::Parse(format!("selector de fecha inválido: {error}")))?;

    let content = document
        .select(&date_selector)
        .next()
        .and_then(|element| element.value().attr("content"))
        .ok_or_else(|| BcvError::Parse("la página no trae la fecha valor".to_owned()))?;

    let date_text = content.split('T').next().unwrap_or(content);
    let rate_date: Date = date_text
        .parse()
        .map_err(|error| BcvError::Parse(format!("fecha valor inválida: {error}")))?;

    let today = laravel::time::today();

    if rate_date > today {
        return Err(BcvError::Parse(
            "la fecha valor publicada está en el futuro".to_owned(),
        ));
    }

    if rate_date < today - 7.days() {
        return Err(BcvError::Parse(
            "la fecha valor publicada es demasiado antigua".to_owned(),
        ));
    }

    let mut rates = Vec::new();
    let mut missing = Vec::new();

    for (currency_code, id) in SUPPORTED {
        let selector = Selector::parse(&format!("#{id} strong")).map_err(|error| {
            BcvError::Parse(format!("selector de {currency_code} inválido: {error}"))
        })?;

        let Some(element) = document.select(&selector).next() else {
            missing.push(currency_code);
            continue;
        };

        let raw = element.text().collect::<String>();
        let rate = parse_rate(&raw)?;

        rates.push(ParsedRate {
            currency_code,
            rate,
        });
    }

    Ok(ParsedPage {
        rate_date,
        rates,
        missing,
    })
}

fn parse_rate(raw: &str) -> Result<Decimal, BcvError> {
    let cleaned: String = raw
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == ',' || *character == '.')
        .collect();

    let normalized = cleaned.replace('.', "").replace(',', ".");

    if normalized.is_empty() {
        return Err(BcvError::Parse("la tasa publicada está vacía".to_owned()));
    }

    let rate: Decimal = normalized
        .parse()
        .map_err(|error| BcvError::Parse(format!("tasa inválida `{raw}`: {error}")))?;

    if rate.is_zero() {
        return Err(BcvError::Parse("la tasa publicada es cero".to_owned()));
    }

    if rate > Decimal::from(10_000_000i64) {
        return Err(BcvError::Parse(format!(
            "la tasa publicada `{raw}` está fuera de rango"
        )));
    }

    Ok(rate.with_scale(8))
}
