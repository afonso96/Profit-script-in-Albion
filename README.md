# 🤖 Albion Online - Bot de Lucro de Mercado

Olá! Seja muito bem-vindo(a)! 👋
Este é um robozinho inteligente (Bot) que varre o mercado do jogo **Albion Online** para você. Ele compara os preços dos itens em várias cidades e, se encontrar algum item que dê muito lucro para comprar e revender, ele te avisa na hora com uma mensagem linda no seu **Discord**!

O projeto foi feito em **Rust**, uma linguagem super rápida e segura.

---

## 🗺️ O que este Bot faz?

1. **Olha o Mercado:** Ele viaja pela internet e pega a lista de preços do Albion.
2. **Faz as Contas:** Ele calcula se a diferença entre o preço de venda e o de compra dá o lucro que você escolheu.
3. **Te Avisa:** Se der lucro, ele te manda um alerta piscando no Discord!
4. **Descansa:** Ele espera 5 minutos e faz tudo de novo, sozinho.

---

## 🚀 Como Preparar o seu Computador (Passo a Passo do Zero)

Não importa se você nunca programou antes! Siga esses passos como se fossem as instruções de um jogo de blocos:

### Passo 1: Instalar o Rust (O motor do Bot)

O Rust é o programa que faz o nosso robô ganhar vida.

- **No Windows:** 1. Baixe o instalador clicando aqui: [rustup-init.exe](https://win.rustup.rs/). 2. Abra o arquivo que você baixou e aperte a tecla `1` e depois o `Enter`.
- **No Mac ou Linux:**
  1. Abra o seu Terminal e cole este comando, depois aperte `Enter`:
     ```bash
     curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
     ```

### Passo 2: Criar o seu Webhook no Discord (Para onde o Bot vai falar)

Precisamos de um canal no Discord para o robô mandar as mensagens.

1. Abra o seu aplicativo do Discord.
2. Entre em um servidor onde você manda (ou crie um servidor novo só para você).
3. Clique na **Engrenagem** (Configurações) ao lado do nome de um canal de texto.
4. Vá em **Integrações** (Integrations) e clique em **Webhooks**.
5. Clique em **Criar Webhook** (New Webhook).
6. Escolha um nome bonito para o seu robô e clique em **Copiar URL do Webhook** (Copy Webhook URL). Guarde esse link!

---

## 🛠️ Configurando o Bot (Super Fácil!)

O robô já vem configurado para vigiar os itens mais vendidos do Albion (como Bolsas, Capas, Montarias e Armas) com um lucro excelente de 40%! Você só precisa dar uma informação para ele:

1. Na pasta do projeto, procure o arquivo chamado `.env`.
2. Abra ele com o Bloco de Notas.
3. Apague o texto `COLE_SEU_LINK_DO_DISCORD_AQUI` e cole o link do seu Webhook do Discord.
4. Salve e feche o arquivo.

Pronto! Você não precisa mexer em mais nada. O robô já sabe exatamente o que fazer.
