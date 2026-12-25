# EzyBiz Solutions — Windows Desktop Client (`EzyBiz-Setup.exe`)

Lightweight **Tauri v2** desktop wrapper for **Billing SaaS**, **Tailoring SaaS**, and **GameDesk** (~6–12 MB installer, ₹0 hosting cost).

## What It Includes
- **Riot-Client-style Launcher:** Pick **Billing SaaS**, **Tailoring SaaS**, or **GameDesk** in one click, with an option to remember & auto-open your last app.
- **Native OS Menu Bar (`Switch App` / `View`):** Jump between apps, reload, or go back without adding floating buttons over your receipts or modals.
- **System Tray Icon:** Quick-launch any app from the Windows taskbar tray.
- **Smart Link Routing:** `wa.me`, `tel:`, `mailto:`, and Google Review links open in WhatsApp / your default browser; EzyBiz, Razorpay, and Google sign-in stay inside the app window.
- **Instant Live Updates:** Every update you deploy to Vercel automatically shows up inside the desktop app without reinstalling.
- **Persistent Login:** WebView2 stores cookies & offline cache locally so customers stay signed in.

## How to Build `EzyBiz-Setup.exe` (Free via GitHub Actions)

You do **not** need to install Rust on your PC:

1. Create a new GitHub repo named **`ezybiz-desktop`** under your account.
2. Push this folder to GitHub:
   ```powershell
   cd D:\ezybiz-projects\ezybiz-desktop
   git remote add origin https://github.com/<your-username>/ezybiz-desktop.git
   git push -u origin main
   ```
3. To get a permanent download link on GitHub Releases, push a tag:
   ```powershell
   git tag v1.0.0
   git push origin v1.0.0
   ```
4. Wait ~4–6 minutes for the **Build Windows Installer (.exe)** Action to finish.
5. Download **`EzyBiz-Setup.exe`** from **Releases → v1.0.0** (or copy its direct URL for the **Download for Windows** button on `ezybizsolutions.in`).

> **Note:** For unsigned builds, Windows SmartScreen shows *"Windows protected your PC"* once during install — click **More info → Run anyway**. Adding a Code Signing Certificate later removes that popup permanently.
