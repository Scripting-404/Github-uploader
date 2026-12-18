# GitPulse Uploader (Android APK Project)

Proyek Android siap build untuk aplikasi **GitPulse Uploader** dengan tampilan **Full-Screen Edge-to-Edge** bergaya GitHub Dark UI.

## Fitur Utama
- **Icon Aplikasi Kustom** sudah terpasang di semua ukuran (`mipmap-mdpi` s/d `mipmap-xxxhdpi`).
- **Setting Akun GitHub** (Personal Access Token, verifikasi profil live, tema Dark / AMOLED / Light).
- **Buat Repository Baru** (Public/Private, README, `.gitignore`, License).
- **Upload File** (single & multi-file dengan progress bar).
- **Buat Folder** (termasuk nested path via `.gitkeep`).
- **Update & Buat File Baru** (Full-screen inline Code Editor + Commit SHA check).
- **Upload ZIP dengan Konfirmasi Wajib**:
  - *Extract lalu Upload*: Hanya isi file & folder hasil extract yang diupload (bukan file `.zip`), dilengkapi opsi *strip root folder*, checklist file, dan *Atomic Batch Commit* via Git Data API.
  - *Langsung Upload ZIP*: Upload file `.zip` utuh ke repo.
- **Fitur Tambahan**: Repo Browser + Breadcrumb, Branch Manager (buat & ganti branch), Riwayat Commit, Markdown README Preview, Copy Clone URL, Hapus File/Repo dengan konfirmasi aman, Activity Log Console.

## Cara Build Menjadi File `.apk` (Tanpa PC / Tanpa Android Studio)
1. Buat repository baru di GitHub.
2. Upload **isi folder proyek ini** (pastikan `.github/workflows/build-apk.yml` ikut terupload).
3. Buka tab **Actions** di repository GitHub Anda.
4. Klik workflow **Build GitPulse APK** → tunggu ±2 menit hingga centang hijau.
5. Unduh file **`GitPulse-Uploader-APK`** di bagian **Artifacts**, extract, lalu install `app-debug.apk` di HP Android Anda.

## Cara Build Menggunakan Android Studio
1. Extract file ZIP ini.
2. Buka folder di Android Studio.
3. Tunggu Gradle Sync selesai → klik **Build > Build Bundle(s) / APK(s) > Build APK(s)**.
