mod models;
mod albion_api;
mod discord;
mod helpers;

use std::env;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let webhook_url = env::var("DISCORD_WEBHOOK_URL")
        .expect("❌ Erro: A variável DISCORD_WEBHOOK_URL não foi definida no .env");
    
    let items_raw = env::var("MONITOR_ITEMS")
        .expect("❌ Erro: A variável MONITOR_ITEMS não foi definida no .env");

    let profit_raw = env::var("MIN_PROFIT_PERCENTAGE")
        .expect("❌ Erro: A variável MIN_PROFIT_PERCENTAGE não foi definida no .env");

    let min_profit: f32 = profit_raw
        .parse()
        .expect("❌ Erro: MIN_PROFIT_PERCENTAGE deve ser um número válido (ex: 40.0)");

    let monitor_items: Vec<&str> = items_raw.split(',').collect();

    println!("🤖 Bot de Arbitragem iniciado com sucesso!");
    println!("📦 Monitorando os itens: {:?}", monitor_items);
    println!("📈 Filtrando lucros maiores ou iguais a: {}%", min_profit);

    loop {
        println!("🔍 Buscando preços atualizados...");

        match albion_api::fetch_prices(&monitor_items).await {
            Ok(data) => {
                let profitable = helpers::filter_profitable_items(&data, min_profit);
                
                if !profitable.is_empty() {
                    println!("📢 {} oportunidades encontradas!", profitable.len());
                    if let Err(e) = discord::notify_profitable_items(&webhook_url, profitable).await {
                        eprintln!("❌ Erro ao enviar para o Discord: {}", e);
                    }
                } else {
                    println!("⚖️ Nenhuma oportunidade lucrativa encontrada.");
                }
            }
            Err(e) => eprintln!("⚠️ Falha ao se conectar com a API do Albion: {}", e),
        }

        println!("😴 Aguardando 5 minutos para a próxima varredura...");
        sleep(Duration::from_secs(300)).await;
    }
}