use crate::models::AlbionPrice;
use crate::helpers::calculate_profit_percentage;
use serde_json::json;
use tokio::time::{sleep, Duration};

pub async fn notify_profitable_items(webhook_url: &str, items: Vec<&AlbionPrice>) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    for item in items {
        let profit = calculate_profit_percentage(item); 

        let embed = json!({
            "title": "🚨 Oportunidade de Lucro!",
            "color": 15158332,
            "fields": [
                { "name": "📦 Item ID", "value": format!("`{}`", item.item_id), "inline": true },
                { "name": "🏙️ Cidade", "value": &item.city, "inline": true },
                { "name": "💰 Preço de Venda Mín.", "value": format!("{} Pratas", item.sell_price_min), "inline": false },
                { "name": "🛒 Ordem de Compra Máx.", "value": format!("{} Pratas", item.buy_price_max), "inline": false },
                { "name": "📈 Lucro Estimado", "value": format!("**{:.2}%**", profit), "inline": false }
            ],
            "footer": { "text": "Albion Arbitrage Bot • Atualizado em tempo real" }
        });

        client.post(webhook_url)
            .json(&json!({ "embeds": [embed] }))
            .send()
            .await?;
        println!("✅ Notificação enviada para o Discord");
        sleep(Duration::from_millis(500)).await;
    }

    Ok(())
}