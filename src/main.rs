use canonical_checker::CanonicalResult;
use std::io::stdin;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input   = String::new();

    println!("Enter one or more URLs separated by spaces");

    stdin().read_line(&mut input).expect("failed to read urls");

    // map the strings because you need String, not &str
    let clean_urls:Vec<String> = input.trim().split_whitespace().map(String::from).collect();

    for url in clean_urls {
        let response = reqwest::get(&url).await?;
        let html = response.text().await?;
        //response died here ^

        let results = CanonicalResult::from_html(&html);
        if results.urls.is_empty() {
            println!("No canonicals found in {:?}", url);
        } else {
            println!("{} has these canonicals {:?}", url, results.urls);
        }
    }


    Ok(())
}