pub struct CanonicalResult {
    pub urls: Vec<String>,
}

impl CanonicalResult {
    pub fn from_html (html: &str) -> Self {
        let mut urls:Vec<String> = Vec::new();
        let document = scraper::Html::parse_document(html);
        let selector = scraper::Selector::parse("link[rel='canonical']").expect("failed to find canonical");

        let canonicals = document.select(&selector);
        // .select(&selector) returns an iterator, which means we just have to loop over the items it returns
        for canonical in canonicals {
            if let Some(url) = canonical.value().attr("href") {
                urls.push(url.to_string())
                }
        }
        
        CanonicalResult {urls}
    }
}