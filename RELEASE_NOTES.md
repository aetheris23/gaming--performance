# Gaming Performance ${{ VERSION }} — Release Notes

> **Auto-generated** — Edit this template in `RELEASE_NOTES.md` untuk custom notes per release.

## 🎮 Gaming Performance ${{ VERSION }}

Sistem optimasi gaming otomatis headless untuk Windows 10/11.

---

## 📦 Download

| File | SHA256 | Ukuran | Deskripsi |
|------|--------|--------|-----------|
| [`GamingPerformance-${{ VERSION }}-Setup.exe`](./GamingPerformance-${{ VERSION }}-Setup.exe) | `{{ SHA256_EXE }}` | `{{ SIZE_EXE }}` | **Installer lengkap** (direkomendasikan) — auto install service + agent startup |
| [`GamingPerformance-${{ VERSION }}-windows-x64.zip`](./GamingPerformance-${{ VERSION }}-windows-x64.zip) | `{{ SHA256_ZIP }}` | `{{ SIZE_ZIP }}` | **Portable ZIP** — extract & jalankan `gaming-performance-installer.exe install` |

> 🔐 **Verifikasi integritas:** Bandingkan SHA256 file yang didownload dengan `SHA256SUMS.txt` di atas.

---

## ✨ Fitur Utama

- **Zero GUI, Zero Config** — Install sekali, main normal
- **Auto Game Detection** — Steam, Epic, Riot, Microsoft Store, emulator
- **Graphics Pipeline** — WGC/DXGI Capture, FSR 1.0, Integer/Bilinear/Lanczos Upscaling, CAS/RCAS/Adaptive Sharpening, Frame Generation (Optical Flow), Frame Pacing
- **Audio Enhancement** — Voice Clarity, Footstep Enhancement, Noise Reduction
- **Network Monitoring** — Ping, Packet Loss, Jitter + Windows QoS
- **System Optimizer** — CPU, RAM, GPU, Thermal Awareness dengan Adaptive Quality
- **Anti-Cheat Safe** — Hanya API Windows resmi (WGC, DXGI, WASAPI), **no memory injection, no DLL injection, no game modification**

---

## ⚙️ Requirements

- Windows 10 1903+ / Windows 11 (64-bit)
- DirectX 11 compatible GPU
- 4 GB RAM minimum (8 GB direkomendasikan)
- Administrator privileges saat install

---

## 🚀 Cara Install

### Opsi 1: Installer EXE (Paling Mudah)
1. Download `GamingPerformance-${{ VERSION }}-Setup.exe`
2. **Klik kanan → Run as Administrator** ⚠️ **WAJIB**
3. Klik **Next** → **Next** → **Finish**
4. Selesai! Service berjalan otomatis. Agent start saat login berikutnya.

### Opsi 2: Portable ZIP
1. Download `GamingPerformance-${{ VERSION }}-windows-x64.zip`
2. Extract ke folder (contoh: `D:\GamingPerformance`)
3. Buka **PowerShell/Command Prompt sebagai Administrator** di folder tersebut
4. Jalankan:
   ```powershell
   .\gaming-performance-installer.exe install
   ```
5. Selesai!

---

## 📝 Changelog

### ✨ Added
- ...

### 🔧 Changed
- ...

### 🐛 Fixed
- ...

### ⚠️ Known Issues
- ...

---

## 🔧 Build dari Source

```powershell
# Prerequisites: Rust 1.75+, Visual Studio 2022 C++ workload, Inno Setup 6
.\scripts\build.ps1 -Configuration Release
.\scripts\package.ps1 -Version "${{ VERSION }}"
```

---

## 📖 Dokumentasi

- [README.md](https://github.com/aetheris23/gaming--performance/blob/main/README.md) — Panduan lengkap dengan visual diagrams
- [SKILLS.md](https://github.com/aetheris23/gaming--performance/blob/main/SKILLS.md) — Kebijakan Anti-Cheat Compatibility
- [PRD.md](https://github.com/aetheris23/gaming--performance/blob/main/PRD.md) — Product Requirements Document
- [CHANGELOG.md](https://github.com/aetheris23/gaming--performance/blob/main/CHANGELOG.md) — Riwayat perubahan lengkap

---

## ⚠️ Disclaimer

> Gaming Performance **tidak berafiliasi** dengan publisher game, vendor anti-cheat, atau produsen hardware.
> Gunakan dengan risiko sendiri. Penulis **tidak bertanggung jawab** atas ban, kerusakan hardware, atau kehilangan data akibat penggunaan software ini.

---

## 📄 Lisensi

**MIT License** — Copyright (c) 2026 Gaming Performance Team