use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AlbionPrice{
    pub item_id: String,
    pub city: String,
    #[serde(default)]
    pub quantity: u32,
    pub sell_price_min: u32,
    pub buy_price_max: u32,
}