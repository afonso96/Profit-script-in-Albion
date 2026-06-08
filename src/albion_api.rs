use crate::models::AlbionPrice;


pub async fn fetch_prices(items: &[&str]) -> Result<Vec<AlbionPrice>, Box<dyn std::error::Error>> {
    let items_joined = items.join(",");
    let url = format!("https://www.albion-online-data.com/api/v2/stats/prices/{}", items_joined);
    
    let response = reqwest::get(&url)
        .await?
        .json::<Vec<AlbionPrice>>()
        .await?;

    Ok(response)
}