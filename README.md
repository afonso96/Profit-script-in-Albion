# 🤖 Albion Online - Market Arbitrage Bot

Hello! Welcome! 👋
This is a smart little robot (Bot) that scans the **Albion Online** market for you. It compares item prices across different cities and, if it finds any item that yields a high profit by buying low and selling high, it alerts you instantly with a beautiful message on your **Discord**!

This project was built from scratch using **Rust**, a lightning-fast and memory-safe programming language.

---

## 🗺️ What does this Bot do?

1. **Scans the Market:** It reaches out to the web and fetches the latest live price list from Albion.
2. **Does the Math:** It calculates whether the difference between the minimum sell price and maximum buy price meets your profit goals.
3. **Alerts You:** If it finds a profitable opportunity, it sends a neat, highlighted message directly to your Discord!
4. **Rests:** It waits for 5 minutes and then does everything all over again, completely on autopilot.

---

## 🚀 How to Set Up Your Computer (Step-by-Step From Scratch)

It doesn't matter if you have never coded before! Just follow these simple steps as if you were following building-block instructions:

### Step 1: Install Rust (The Bot's Engine)
Rust is the core program that gives life to our robot.
* **On Windows:** 1. Download the installer by clicking here: [rustup-init.exe](https://win.rustup.rs/).
  2. Open the downloaded file, type `1` and hit `Enter`.
* **On Mac or Linux:**
  1. Open your Terminal, paste the following command, and hit `Enter`:
     ```bash
     curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
     ```

### Step 2: Create a Discord Webhook (Where the Bot will talk)
We need a dedicated channel on Discord for the robot to send its alerts.
1. Open your Discord app.
2. Go into a server where you have permissions (or create a new server just for yourself).
3. Click on the **Gear icon** (Settings) next to the text channel's name.
4. Go to **Integrations** and click on **Webhooks**.
5. Click on **New Webhook**.
6. Choose a cool name for your robot and click on **Copy Webhook URL**. Keep this link handy!

---

## 🛠️ Configuring the Bot (Super Easy!)

The robot comes pre-configured out of the box to monitor the most highly-traded items in Albion (such as Bags, Capes, Mounts, and Weapons) looking for a solid 40% profit! You only need to provide one single piece of information:

1. Inside the project folder, look for a file named `.env`.
2. Open it using Notepad or any text editor.
3. Erase the text `COLE_SEU_LINK_DO_DISCORD_AQUI` or `PASTE_YOUR_DISCORD_LINK_HERE` and paste your Discord Webhook URL.
4. Save and close the file.

```env
# =========================================================================
# 🤖 ALBION BOT CONFIGURATION
# =========================================================================

# 1. MANDATORY: Paste your Discord Webhook URL link here:
DISCORD_WEBHOOK_URL=[https://discord.com/api/webhooks/123456/abcdefg](https://discord.com/api/webhooks/123456/abcdefg)

# 2. MONITORED ITEMS: Highly-traded T3 and T4 items are pre-configured!
# (Bags, Capes, Oxen, Horses, Swords, Axes, Firestaffs, and Armor Sets)
MONITOR_ITEMS=T3_BAG,T4_BAG,T3_CAPE,T4_CAPE,T3_MOUNT_OX,T4_MOUNT_OX,T3_MOUNT_HORSE,T4_MOUNT_HORSE,T3_MAIN_SWORD,T4_MAIN_SWORD,T3_MAIN_AXE,T4_MAIN_AXE,T3_MAIN_FIRESTAFF,T4_MAIN_FIRESTAFF,T3_ARMOR_PLATE_SET1,T4_ARMOR_PLATE_SET1,T3_ARMOR_LEATHER_SET1,T4_ARMOR_LEATHER_SET1,T3_ARMOR_CLOTH_SET1,T4_ARMOR_CLOTH_SET1

# 3. MINIMUM PROFIT: Pre-configured at 40% so you can make plenty of silver!
MIN_PROFIT_PERCENTAGE=40.0
