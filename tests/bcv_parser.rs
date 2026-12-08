use app::bcv::parser;
use laravel::testing::prelude::*;

fn page(date: &str, usd: &str, eur: &str, cny: &str, try_rate: &str, rub: &str) -> String {
    format!(
        r#"<html><body>
            <span property="dc:date" datatype="xsd:dateTime" content="{date}T00:00:00-04:00" class="date-display-single">{date}</span>
            <div id="dolar"><strong class="strong-tb">{usd}</strong></div>
            <div id="euro"><strong class="strong-tb">{eur}</strong></div>
            <div id="yuan"><strong class="strong-tb">{cny}</strong></div>
            <div id="lira"><strong class="strong-tb">{try_rate}</strong></div>
            <div id="rublo"><strong class="strong-tb">{rub}</strong></div>
        </body></html>"#
    )
}

#[laravel::test]
fn parses_all_bcv_currencies(_app: Application) {
    let today = laravel::time::today().to_string();
    let html = page(
        &today,
        "936,96040000",
        "1.017,39845034",
        "140,56655064",
        "18,36933771",
        "11,26835574",
    );

    let parsed = parser::parse(&html).expect("the BCV page should parse");

    assert_eq!(parsed.rate_date.to_string(), today);
    assert!(parsed.missing.is_empty());
    assert_eq!(parsed.rates.len(), 5);

    let usd = parsed
        .rates
        .iter()
        .find(|rate| rate.currency_code == "USD")
        .expect("USD is present");
    assert_eq!(usd.rate.with_scale(8).to_string(), "936.96040000");

    let eur = parsed
        .rates
        .iter()
        .find(|rate| rate.currency_code == "EUR")
        .expect("EUR is present");
    assert_eq!(eur.rate.with_scale(8).to_string(), "1017.39845034");
}

#[laravel::test]
fn reports_missing_currencies(_app: Application) {
    let today = laravel::time::today().to_string();
    let html = r#"<html><body>
        <span property="dc:date" content="DATE" class="date-display-single">today</span>
        <div id="dolar"><strong class="strong-tb">936,96040000</strong></div>
    </body></html>"#
        .replace("DATE", &format!("{today}T00:00:00-04:00"));

    let parsed = parser::parse(&html).expect("the partial page should parse");

    assert_eq!(parsed.rates.len(), 1);
    assert_eq!(parsed.missing.len(), 4);
    assert!(parsed.missing.contains(&"EUR"));
}

#[laravel::test]
fn rejects_a_zero_rate(_app: Application) {
    let today = laravel::time::today().to_string();
    let html = page(
        &today,
        "0",
        "1.017,39845034",
        "140,56655064",
        "18,36933771",
        "11,26835574",
    );

    assert!(parser::parse(&html).is_err());
}

#[laravel::test]
fn rejects_an_old_rate_date(_app: Application) {
    use laravel::time::ToSpan;

    let old = (laravel::time::today() - 10.days()).to_string();
    let html = page(
        &old,
        "936,96040000",
        "1.017,39845034",
        "140,56655064",
        "18,36933771",
        "11,26835574",
    );

    assert!(parser::parse(&html).is_err());
}
