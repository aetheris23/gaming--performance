# Gaming Performance

**Sistem Optimasi Gaming Otomatis untuk Windows**  
*Install sekali. Jalankan diam. Optimasi otomatis. Main normal.*

---

## 🎮 Apa Itu Gaming Performance?

Gaming Performance adalah aplikasi **tanpa antarmuka (headless)** yang berjalan di latar belakang Windows untuk meningkatkan performa game Anda secara otomatis:

| Apa yang Dilakukan | Cara Kerja |
|-------------------|------------|
| 🎯 **Deteksi Game Otomatis** | Kenali game dari Steam, Epic, Riot, Microsoft Store, emulator, dll. |
| 📈 **Tingkatkan FPS & Kelancaran** | Upscaling (FSR 1.0), Sharpening, Frame Generation, Frame Pacing |
| 🔊 **Perbaiki Audio** | Voice clarity, footstep enhancement, noise reduction |
| 🌐 **Pantau Jaringan** | Ping, packet loss, jitter monitoring |
| ⚡ **Optimasi Sistem** | CPU, RAM, GPU, thermal management |
| 🛡️ **Aman untuk Anti-Cheat** | Tidak inject memory, tidak modifikasi game, pakai API Windows resmi |

> **Filosofi:** *Install Once. Run Silently. Optimize Automatically. Play Normally.*

---

## 📋 Persyaratan Sistem

| Komponen | Minimum | Direkomendasikan |
|----------|---------|------------------|
| **OS** | Windows 10 1903+ (64-bit) | Windows 11 (64-bit) |
| **GPU** | DirectX 11 compatible | DirectX 12 / Vulkan capable |
| **RAM** | 4 GB | 8 GB+ |
| **Hak Akses** | Administrator (saat install) | - |

✅ **Tidak perlu:** Rust, .NET, Java, Python, Visual Studio, atau software tambahan apa pun.

---

## 🚀 Cara Install (Pilih Satu)

### 📊 Alur Instalasi Visual

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         INSTALLATION FLOW                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   ┌──────────────┐     ┌──────────────┐     ┌──────────────┐               │
│   │  DOWNLOAD    │────▶│  RUN AS      │────▶│   INSTALL    │               │
│   │  .exe / .zip │     │  ADMINISTRATOR│    │  (Next/Next) │               │
│   └──────────────┘     └──────────────┘     └──────┬───────┘               │
│                                                     │                        │
│                         ┌───────────────────────────┘                        │
│                         ▼                                                      │
│              ┌────────────────────────┐                                       │
│              │   AUTO SETUP           │                                       │
│              │  ✓ Copy to Program Files│                                      │
│              │  ✓ Install Windows Service│                                    │
│              │  ✓ Register Agent Startup│                                     │
│              │  ✓ Create Default Config │                                     │
│              │  ✓ Start Service         │                                     │
│              └───────────┬──────────────┘                                       │
│                          │                                                       │
│                          ▼                                                       │
│              ┌────────────────────────┐                                       │
│              │   SELESAI! 🎉          │                                       │
│              │  Service: Running      │                                       │
│              │  Agent: Auto on Login  │                                       │
│              └────────────────────────┘                                       │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Opsi 1: Installer `.exe` (Paling Mudah, Direkomendasikan)

1. **Download** `GamingPerformance-<versi>-Setup.exe` dari [GitHub Releases](https://github.com/aetheris23/gaming--performance/releases)
2. **Klik kanan → Run as Administrator** ⚠️ **WAJIB**
3. Klik **Next** → **Next** → **Finish**
4. **Selesai!** Service berjalan otomatis. Agent akan jalan saat Anda login Windows berikutnya.

### Opsi 2: Portable ZIP (Tanpa Installer)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         PORTABLE ZIP STEPS                                  │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   1. Download ZIP → Extract ke folder (contoh: D:\GamingPerformance)       │
│                                                                             │
│   2. Buka PowerShell/CMD sebagai Administrator di folder itu              │
│      ┌────────────────────────────────────────────────────────────────┐    │
│      │  PS D:\GamingPerformance> .\gaming-performance-installer.exe   │    │
│      │                                                              │    │
│      │  [INFO] Installing Gaming Performance...                     │    │
│      │  [INFO] Service installed successfully                       │    │
│      │  [INFO] Agent startup configured                             │    │
│      │  [INFO] Installation completed successfully!                 │    │
│      └────────────────────────────────────────────────────────────────┘    │
│                                                                             │
│   3. Selesai!                                                               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 🎮 Cara Pakai (Setelah Install)

**Anda tidak perlu buka aplikasi, tidak perlu setting apa pun.**

### 🔄 Alur Otomatis Saat Main Game

```
┌────────────────────────────────────────────────────────────────────────────────┐
│                         GAMING PERFORMANCE LIFECYCLE                           │
├────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐  │
│  │  WINDOWS    │────▶│   SERVICE   │────▶│   AGENT     │────▶│   GAME      │  │
│  │  BOOT       │     │  (Session 0)│     │  (User Sess)│     │  LAUNCH     │  │
│  └─────────────┘     └──────┬──────┘     └──────┬──────┘     └──────┬──────┘  │
│                             │                    │                    │          │
│                             ▼                    ▼                    ▼          │
│                    ┌────────────────┐   ┌────────────────┐   ┌────────────────┐  │
│                    │ Auto Start     │   │ Connect to     │   │ Detect Process │  │
│                    │ Windows Service│   │ Service via    │   │ & Window       │  │
│                    │                │   │ Named Pipe     │   │                │  │
│                    └────────────────┘   └────────────────┘   └───────┬────────┘  │
│                                                                      │          │
│                                                                      ▼          │
│                                                        ┌────────────────────────┐│
│                                                        │  OPTIMIZATION ACTIVE   ││
│                                                        │  ┌──────────────────┐  ││
│                                                        │  │ Graphics Engine  │  ││
│                                                        │  │ • Capture (WGC)  │  ││
│                                                        │  │ • Upscaling      │  ││
│                                                        │  │ • Sharpening     │  ││
│                                                        │  │ • Frame Gen      │  ││
│                                                        │  │ • Frame Pacing   │  ││
│                                                        │  └──────────────────┘  ││
│                                                        │  ┌──────────────────┐  ││
│                                                        │  │ Audio Engine     │  ││
│                                                        │  │ • Voice Clarity  │  ││
│                                                        │  │ • Footstep Boost │  ││
│                                                        │  │ • Noise Reduct   │  ││
│                                                        │  └──────────────────┘  ││
│                                                        │  ┌──────────────────┐  ││
│                                                        │  │ Network Monitor  │  ││
│                                                        │  │ • Ping/Loss/Jitter│ ││
│                                                        │  └──────────────────┘  ││
│                                                        │  ┌──────────────────┐  ││
│                                                        │  │ System Optimizer │  ││
│                                                        │  │ • CPU/GPU/RAM    │  ││
│                                                        │  │ • Thermal        │  ││
│                                                        │  └──────────────────┘  ││
│                                                        └───────────┬────────────┘│
│                                                                    │             │
│                                                                    ▼             │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐  │
│  │   GAME      │────▶│   AGENT     │────▶│   SERVICE   │────▶│  RESOURCES  │  │
│  │   CLOSE     │     │  STOP OPT   │     │  RELEASE    │     │  FREED      │  │
│  └─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘  │
│                                                                                 │
└────────────────────────────────────────────────────────────────────────────────┘
```

### Indikator Berjalan
- **Tidak ada** icon di system tray
- **Tidak ada** jendela yang muncul
- Cek lewat **Task Manager** → tab *Services* → cari `GamingPerformanceService` (Status: Running)
- Log ada di: `%LOCALAPPDATA%\GamingPerformance\logs\`

---

## 🎯 Fitur Optimasi yang Aktif Otomatis

### Grafis (Graphics)
| Fitur | Deskripsi | GPU Support |
|-------|-----------|-------------|
| **Capture** | Ambil frame game via Windows Graphics Capture / DXGI | Semua GPU |
| **Upscaling FSR 1.0** | Naikkan resolusi render → output lebih tajam | Semua GPU |
| **Integer Scaling** | Pixel-perfect scaling (2x, 3x, 4x) | Semua GPU |
| **Sharpening CAS/RCAS** | Tajamkan detail tanpa *ringing artifacts* | Semua GPU |
| **Frame Generation** | Buat frame sintetis antar frame asli (optical flow) | GPU Dedicated (disarankan) |
| **Frame Pacing** | Stabilkan frame time, kurangi stutter | Semua GPU |

### Audio
| Fitur | Deskripsi |
|-------|-----------|
| **Voice Clarity** | Perjelas suara tim/voice chat, kurangi noise |
| **Footstep Enhancement** | Tingkatkan frekuensi langkah kaki (200-2000 Hz) |
| **Noise Reduction** | Kurangi background noise, pertahankan spatial audio |

### Jaringan (Network)
| Fitur | Deskripsi |
|-------|-----------|
| **Ping Monitoring** | Ukur latency ke server game / DNS |
| **Packet Loss Detection** | Deteksi paket hilang real-time |
| **Jitter Analysis** | Pantau variasi latency |
| **QoS (Opsional)** | Prioritaskan traffic game di Windows |

### Sistem
- CPU: Prioritas game, core parking management
- RAM: Working set optimization, *tanpa* aggressive memory cleaning
- GPU: Hardware scheduling, power management
- Thermal: Deteksi throttling → turunkan kualitas optimasi otomatis

### 🧠 Adaptive Quality System (Otomatis Turunkan/Naikkan Kualitas)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    ADAPTIVE QUALITY DECISION FLOW                           │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │                    RESOURCE MONITOR (every 1s)                      │   │
│   │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐            │   │
│   │  │ CPU %    │  │ GPU %    │  │ RAM %    │  │ Temp °C  │            │   │
│   │  └────┬─────┘  └────┬─────┘  └────┬─────┘  └────┬─────┘            │   │
│   └───────┼────────────┼────────────┼────────────┼────────┘            │   │
│           │            │            │            │                      │   │
│           ▼            ▼            ▼            ▼                      │   │
│   ┌─────────────────────────────────────────────────────────────────┐   │
│   │              PRESSURE LEVEL CALCULATION                         │   │
│   │  LOW (<50%)  →  MEDIUM (50-75%)  →  HIGH (75-90%)  →  CRITICAL│   │
│   └────────────────────────────┬────────────────────────────────────┘   │
│                                │                                        │
│                                ▼                                        │
│   ┌─────────────────────────────────────────────────────────────────┐   │
│   │              QUALITY RECOMMENDATION                             │   │
│   │                                                                 │   │
│   │  LOW:       Ultra Quality  │  Frame Gen: ON   │  Sharpen: 1.0  │   │
│   │  MEDIUM:    Quality        │  Frame Gen: ON   │  Sharpen: 0.8  │   │
│   │  HIGH:      Balanced       │  Frame Gen: AUTO │  Sharpen: 0.5  │   │
│   │  CRITICAL:  Performance    │  Frame Gen: OFF  │  Sharpen: 0.2  │   │
│   │                                                                 │   │
│   │  🔄 Transisi halus (hysteresis) — tidak naik/turun tiba-tiba  │   │
│   └─────────────────────────────────────────────────────────────────┘   │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## ❓ FAQ (Pertanyaan Sering)

### Q: Apakah ini aman untuk game kompetitif (Valorant, LoL, CS2, dll.)?
**A:** Ya, dirancang **anti-cheat safe**. Hanya pakai API Windows resmi (Windows Graphics Capture, DXGI). **Tidak** inject DLL, **tidak** baca/tulis memory game, **tidak** modifikasi eksekusi game. Lihat [Kebijakan Anti-Cheat](SKILLS.md).

### Q: Mengapa tidak ada icon di system tray / tidak ada GUI?
**A:** By design. Filosofi kami: *Zero GUI, Zero Manual Config*. Semua otomatis.

### Q: Bagaimana cara tau kalau berjalan?
**A:** Cek Task Manager → Services → `GamingPerformanceService` (Running). Atau cek log di `%LOCALAPPDATA%\GamingPerformance\logs\`.

### Q: Apakah ini mengurangi FPS malah?
**A:** Sistem punya **adaptive quality**. Kalau GPU/CPU penuh, optimasi otomatis diturunkan/dimatikan supaya tidak bikin lag. Target: *overhead < 1% idle, minimal saat game jalan*.

### Q: Bisa uninstall gampang?
**A:** Ya. 3 cara: (1) Start Menu → Gaming Performance → Uninstall, (2) Windows Settings → Apps → Gaming Performance → Uninstall, (3) Jalankan installer lagi → pilih Uninstall.

### Q: Support laptop dengan GPU integrated (Intel HD/UHD/Iris)?
**A:** Ya. Capture, upscaling, sharpening, audio, network jalan normal. Frame Generation mungkin terbatas (butuh GPU headroom).

### Q: Config file di mana? Bisa diedit?
**A:** `%LOCALAPPDATA%\GamingPerformance\config.toml`. **Tidak perlu diedit** — default sudah optimal. Edit hanya kalau *advanced user* mau custom.

---

## 🔧 Troubleshooting

### 🔍 Quick Diagnosis Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         TROUBLESHOOTING QUICK START                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│   MASALAH?                                                                   │
│      │                                                                       │
│      ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ Install │──────▶│ JALANKAN SEBAGAI ADMINISTRATOR                   │   │
│   │ Gagal?  │       │ (Klik kanan file .exe → Run as Administrator)    │   │
│   └────┬────┘       └──────────────────────────────────────────────────┘   │
│        │ NO                                                                    │
│        ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ Game    │──────▶│ SET GAME KE WINDOWED / BORDERLESS FULLSCREEN     │   │
│   │ Tidak   │       │ (Exclusive Fullscreen blokir Windows Graphics    │   │
│   │ Terdeteksi?│    │  Capture API)                                    │   │
│   └────┬────┘       └──────────────────────────────────────────────────┘   │
│        │ NO                                                                    │
│        ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ FPS     │──────▶│ 1. Tutup app background (browser, Discord, dll)  │   │
│   │ Turun/  │       │ 2. Cek log: %LOCALAPPDATA%\GamingPerformance\    │   │
│   │ Stutter?│       │    logs\gaming-performance-YYYY-MM-DD.log        │   │
│   └────┬────┘       │ 3. Frame Gen otomatis OFF kalau GPU penuh        │   │
│        │ NO         └──────────────────────────────────────────────────┘   │
│        ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ Anti-   │──────▶│ 1. Fitur bermasalah AUTO DISABLE (cek log)       │   │
│   │ Cheat   │       │ 2. Jangan pakai injector/overlay lain bersamaan  │   │
│   │ Blok?   │       │ 3. Laporkan ke GitHub Issues dengan log          │   │
│   └────┬────┘       └──────────────────────────────────────────────────┘   │
│        │ NO                                                                    │
│        ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ Service │──────▶│ 1. Win+R → services.msc → GamingPerformanceService│  │
│   │ Stop?   │       │    → Right-click → Start                         │   │
│   └────┬────┘       │ 2. Atau reinstall (installer akan perbaiki)      │   │
│        │ NO         └──────────────────────────────────────────────────┘   │
│        ▼                                                                       │
│   ┌─────────┐   YES ┌──────────────────────────────────────────────────┐   │
│   │ Audio   │──────▶│ 1. Cek Sound Settings → Output Device           │   │
│   │ Masalah?│       │ 2. Gaming Performance pakai device aktif saat   │   │
│   └────┬────┘       │    game jalan (bukan device default Windows)    │   │
│        │ NO         └──────────────────────────────────────────────────┘   │
│        ▼                                                                       │
│   🎉 MASALAH LAIN? → Buka GitHub Issues + sertakan file log               │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Detail Solusi Umum

| Masalah | Solusi |
|---------|--------|
| **Installer gagal / "Access denied"** | Jalankan sebagai **Administrator** (Run as Administrator) |
| **Game tidak terdeteksi** | Pastikan game jalan di mode *Windowed* atau *Borderless Fullscreen*. Exclusive fullscreen bisa ngeblok capture. |
| **FPS turun / stutter** | Cek log error. Mungkin GPU penuh → frame generation otomatis mati. Coba tutup app background lain. |
| **Anti-cheat blok / game crash** | Fitur bermasalah otomatis dimatikan. Cek log untuk detail. Laporkan issue ke GitHub. |
| **Service tidak jalan** | `services.msc` → cari `GamingPerformanceService` → Start. Atau reinstall. |
| **Audio aneh / tidak keluar suara** | Cek *default audio device* di Windows. Gaming Performance pakai device yang aktif saat game jalan. |

---

## 🗑️ Uninstall

**Cara 1 (Start Menu):**  
`Start` → `Gaming Performance` → `Uninstall Gaming Performance`

**Cara 2 (Settings):**  
`Win+I` → `Apps` → `Installed apps` → cari `Gaming Performance` → `...` → `Uninstall`

**Cara 3 (Installer):**  
Jalankan `GamingPerformance-Setup.exe` lagi → pilih **Uninstall**

> Uninstaller akan: hentikan service, hapus startup entry, hapus binary, hapus config (opsional), hapus log, bersihkan registry.

---

## 📁 Lokasi File Penting

### 📂 Struktur Folder Setelah Install

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    INSTALLED FILE STRUCTURE                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  C:\Program Files\GamingPerformance\          ← BINARIES (Admin only)       │
│  ├── gaming-performance-service.exe           │  Windows Service            │
│  ├── gaming-performance-agent.exe             │  User Session Agent         │
│  ├── gaming-performance-installer.exe         │  Install/Uninstall/Upgrade  │
│  └── default_config.toml                      │  Default Config Template    │
│                                                                              │
│  %LOCALAPPDATA%\GamingPerformance\            ← USER DATA (Per User)        │
│  ├── config.toml                              │  Active Config (editable)   │
│  └── logs\                                    │  Daily Rotating Logs        │
│      ├── gaming-performance-2026-01-15.log    │  JSON Format, Structured    │
│      ├── gaming-performance-2026-01-16.log    │                              │
│      └── ...                                  │                              │
│                                                                              │
│  Windows System Locations:                     │  MANAGED BY INSTALLER       │
│  ├── Services.msc → GamingPerformanceService  │  Auto-start, Recovery       │
│  └── Registry: HKCU\...\Run\GamingPerformanceAgent│  Agent auto-login       │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Detail Lokasi

| Jenis | Lokasi |
|-------|--------|
| **Binary (installer)** | `C:\Program Files\GamingPerformance\` |
| **Config** | `%LOCALAPPDATA%\GamingPerformance\config.toml` |
| **Log** | `%LOCALAPPDATA%\GamingPerformance\logs\gaming-performance-YYYY-MM-DD.log` |
| **Service** | `services.msc` → `GamingPerformanceService` |
| **Agent Startup** | Registry: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\GamingPerformanceAgent` |

---

## 🔄 Update ke Versi Baru

### 🔄 Update Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         UPDATE PROCESS                                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│   ┌──────────────┐     ┌──────────────┐     ┌──────────────┐               │
│   │  DOWNLOAD    │────▶│  RUN NEW     │────▶│  AUTO UPGRADE │               │
│   │  NEW VERSION │     │  INSTALLER   │     │  (Preserves)  │               │
│   └──────────────┘     └──────────────┘     └──────┬───────┘               │
│                                                     │                        │
│                         ┌───────────────────────────┘                        │
│                         ▼                                                      │
│              ┌────────────────────────┐                                       │
│              │   WHAT'S PRESERVED     │                                       │
│              │  ✓ Config (config.toml)│                                       │
│              │  ✓ Logs                │                                       │
│              │  ✓ Service registration│                                       │
│              │  ✓ Agent startup entry │                                       │
│              │  ✓ User preferences    │                                       │
│              └───────────┬──────────────┘                                       │
│                          │                                                       │
│                          ▼                                                       │
│              ┌────────────────────────┐                                       │
│              │   WHAT'S UPDATED       │                                       │
│              │  ✓ Service binary      │                                       │
│              │  ✓ Agent binary        │                                       │
│              │  ✓ Installer binary    │                                       │
│              │  ✓ Shaders (jika ada)  │                                       │
│              │  ✓ Default config      │                                       │
│              │  ✓ New features/fixes  │                                       │
│              └───────────┬──────────────┘                                       │
│                          │                                                       │
│                          ▼                                                       │
│              ┌────────────────────────┐                                       │
│              │   SELESAI!             │                                       │
│              │  Service restart otomatis                                    │
│              │  Agent reload saat login berikutnya                          │
│              └────────────────────────┘                                       │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Cara Update:**
1. Download installer/zip versi baru dari [Releases](https://github.com/aetheris23/gaming--performance/releases)
2. Jalankan installer baru (akan upgrade otomatis, config & log **dipertahankan**)
3. Atau: uninstall lama → install baru (bersih total)

---

## 🛡️ Keamanan & Privasi

- **Tidak ada telemetry** dikirim ke server eksternal
- **Tidak ada data game** yang diupload
- **Semua config & log** disimpan **lokal** di PC Anda
- **Open source** — kode bisa diaudit di GitHub
- **Code signing** (pada release resmi) memastikan binary tidak dimodifikasi

### 🛡️ Anti-Cheat Safety Architecture (Mengapa Aman)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    ANTI-CHEAT COMPATIBILITY MODEL                           │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│   ❌ YANG TIDAK DILAKUKAN (Dilarang Keras)                                  │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ❌ ReadProcessMemory / WriteProcessMemory                          │   │
│   │  ❌ CreateRemoteThread / DLL Injection                              │   │
│   │  ❌ Detour / Hook game functions                                    │   │
│   │  ❌ Modify game executable / memory                                 │   │
│   │  ❌ Interfere dengan anti-cheat driver (Vanguard, BattlEye, EAC)   │   │
│   │  ❌ Baca/ubah game assets, shader, config                           │   │
│   │  ❌ Manipulasi input (mouse/keyboard)                               │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│   ✅ YANG DILAKUKAN (API Resmi Windows)                                     │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ✅ Windows Graphics Capture API (WGC) — Microsoft signed           │   │
│   │     └─ Capture frame buffer tanpa inject ke proses game             │   │
│   │  ✅ DXGI Desktop Duplication — Standard DirectX API                 │   │
│   │     └─ Fallback capture method, fully documented                    │   │
│   │  ✅ WASAPI Audio Session — Standard Windows Audio API               │   │
│   │     └─ Process audio output, bukan intercept input                  │   │
│   │  ✅ Windows QoS (qWAVE) — Optional, user-controlled                 │   │
│   │     └─ Prioritaskan packet, bukan modifikasi packet                 │   │
│   │  ✅ Process/Window Enumeration — Public Windows APIs                │   │
│   │     └─ Hanya baca nama proses & title window, bukan memory          │   │
│   │  ✅ System Monitoring (WMI, Performance Counters)                   │   │
│   │     └─ Read-only system metrics                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│   🔒 ISOLASI PROSES                                                          │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │                                                                     │   │
│   │   GAME PROCESS                    GAMING PERFORMANCE                │   │
│   │   ┌─────────────┐                  ┌─────────────────────┐         │   │
│   │   │ Game Memory │                  │ Service (Session 0) │         │   │
│   │   │ (Protected) │                  │ • Hardware Detect   │         │   │
│   │   └─────────────┘                  │ • Resource Manager  │         │   │
│   │        ▲                            └──────────┬────────┘         │   │
│   │        │                                   │                   │   │
│   │        │         ┌──────────────────────────┘                   │   │
│   │        │         │                                                  │   │
│   │        │         ▼                                                  │   │
│   │        │  ┌─────────────┐      ┌─────────────────────┐            │   │
│   │        │  │   WGC/DXGI  │─────▶│   Agent (User)      │            │   │
│   │        │  │  (Capture)  │      │ • Graphics Pipeline │            │   │
│   │        │  │  Read-Only  │      │ • Audio/Network     │            │   │
│   │        │  └─────────────┘      │ • System Optimizer  │            │   │
│   │        │                       └─────────────────────┘            │   │
│   │        │                                │                         │   │
│   │        │                                ▼                         │   │
│   │        │                       ┌─────────────┐                   │   │
│   │        │                       │  OUTPUT     │                   │   │
│   │        │                       │  (Display)  │                   │   │
│   │        │                       └─────────────┘                   │   │
│   │        │                                ▲                         │   │
│   │        │                                │                         │   │
│   │   ┌────┴────┐                  ┌────────┴────────┐               │   │
│   │   │ ANTI-   │                  │  ZERO INTERACTION│               │   │
│   │   │ CHEAT   │◀─────────────────│  WITH GAME MEM   │               │   │
│   │   │ DRIVER  │   No Touch!      │                  │               │   │
│   │   └─────────┘                  └──────────────────┘               │   │
│   │                                                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│   ⚠️ CATATAN: Tidak ada software yang bisa menjamin 100% anti-cheat safe.   │
│   Sistem ini dirancang meminimalkan risiko dengan hanya pakai API resmi.   │
│   Jika anti-cheat game blokir fitur tertentu → fitur tsb AUTO DISABLE.     │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 📄 Lisensi

**MIT License** — lihat [LICENSE](LICENSE)  
Copyright (c) 2026 Gaming Performance Team

---

## ⚠️ Disclaimer

> Gaming Performance **tidak berafiliasi** dengan publisher game, vendor anti-cheat, atau produsen hardware.  
> Gunakan dengan risiko sendiri. Penulis **tidak bertanggung jawab** atas ban, kerusakan hardware, atau kehilangan data akibat penggunaan software ini.

---

## 🔗 Link Berguna

- 📥 **Download Release:** [GitHub Releases](https://github.com/aetheris23/gaming--performance/releases)
- 🐛 **Lapor Bug / Request Fitur:** [GitHub Issues](https://github.com/aetheris23/gaming--performance/issues)
- 📖 **Kebijakan Anti-Cheat:** [SKILLS.md](SKILLS.md)
- 🏗️ **Dokumen Desain (PRD):** [PRD.md](PRD.md)
- 💬 **Diskusi:** [GitHub Discussions](https://github.com/aetheris23/gaming--performance/discussions)

---

**Enjoy gaming! 🎮**  
*Tim Gaming Performance*