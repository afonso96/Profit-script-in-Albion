use crate::models::AlbionPrice;

pub fn calculate_profit_percentage(albion_info: &AlbionPrice) -> f32 {
    if albion_info.buy_price_max == 0 { return 0.0; }

    let sell = albion_info.sell_price_min as f32;
    let buy = albion_info.buy_price_max as f32;

    ((sell - buy) / buy) * 100.0
}


pub fn filter_profitable_items(items: &Vec<AlbionPrice>, min_profit: f32) -> Vec<&AlbionPrice> {
    let mut profitable_items = Vec::new();
    for item in items {
        let profit_percentage = calculate_profit_percentage(item);

        if profit_percentage >= min_profit {
            profitable_items.push(item);
        }
    }
    profitable_items
}