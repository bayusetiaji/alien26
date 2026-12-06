# ALIEN 26 — Game Design Document

| Field | Isi |
| --- | --- |
| Judul | **ALIEN 26** |
| Genre | Fixed shooter / arcade |
| Perspektif | 2D, layar tunggal |
| Platform | Desktop (target utama Windows; kode portabel via macroquad) |
| Teknologi | Rust + macroquad 0.4.16 |
| Mode | Single-player |
| Resolusi virtual | 960 × 720 (4:3) |
| Durasi sesi | ±2–10 menit |
| Versi dokumen | 1.0 — 6 Desember 2026 |
| Status | *As-built*: mendokumentasikan implementasi yang ada saat ini |

Dokumen ini menjelaskan desain **ALIEN 26** sebagai tiruan *Space Invaders*:
apa yang ingin dicapai, aturan main, angka tuning, presentasi, dan keputusan
teknis di baliknya. Semua nilai di bawah ini berasal dari build saat ini dan
bisa berubah bila tuning di `src/game.rs` diubah.

---

## 1. Ringkasan

**ALIEN 26** adalah game arcade layar tunggal di mana pemain mengendalikan
satu kapal di bagian bawah layar, menghadapi formasi 5 × 11 alien yang
bergerak makin cepat seiring formasi menipis. Pemain hanya boleh memiliki
satu peluru aktif, sehingga setiap tembakan adalah keputusan yang harus
diperhitungkan. Shield yang bisa hancur, bom musuh, dan UFO bonus memberi
lapisan taktis di atas formula klasik.

Game ini **tidak memakai aset eksternal**: seluruh sprite dibuat dari
persegi piksel, seluruh suara disintesis menjadi WAV di memori saat startup,
dan high score disimpan sebagai file teks sederhana.

**Fantasi pemain:** “Bertahan sendirian di bawah hujan bom, membaca pola
gerak formasi, dan menembak tepat sebelum alien menyentuh garis pertahanan.”

---

## 2. Visi dan Pillars

### Visi

Menghadirkan kembali ketegangan arcade *Space Invaders* dengan kontrol yang
lebih responsif dan presentasi neon CRT yang bersih, tanpa kehilangan
kesederhanaan satu kapal–satu peluru.

### Design pillars

1. **Autentik tapi responsif.** Aturan klasik dipertahankan (satu peluru,
   formasi turun, shield hancur), tetapi gerak dan tembakan dibuat lebih
   snappy daripada versi aslinya.
2. **Satu tembakan, satu keputusan.** Peluru tunggal memaksa pemain memilih
   target dan timing, bukan menembak terus-menerus tanpa berpikir.
3. **Keterbacaan di atas efek.** Partikel, glow, dan scanline tidak boleh
   menutupi posisi alien, bom, atau peluru.
4. **Tanpa aset eksternal.** Semua visual dan audio dihasilkan dari kode;
   proyek bisa dijalankan hanya dengan `cargo run`.
5. **Umpan balik 8-bit.** Setiap aksi penting—tembakan, alien mati, player
   kena, wave selesai—punya respons visual dan audio yang berbeda.

---

## 3. Target Audiens dan Platform

- **Audiens:** penggemar arcade klasik, pemain kasual yang ingin sesi singkat,
  dan pembaca kode yang ingin contoh game Rust/macroquad yang lengkap.
- **Platform:** desktop. Target utama Windows; macroquad membuat kode yang
  sama dapat dibangun untuk Linux/macOS.
- **Input:** keyboard.
- **Koneksi:** tidak dibutuhkan.
- **Penyimpanan:** satu file `alien26.highscore` di direktori kerja.

---

## 4. Core Loop

### Loop mikro (detik ke detik)

1. Bergerak kiri/kanan untuk menghindari bom dan mencari sudut tembak.
2. Tembak alien prioritas (baris atas bernilai lebih tinggi).
3. Manfaatkan shield, tetapi ingat shield juga hancur oleh tembakan sendiri.
4. Kejar UFO saat melintas untuk skor besar.

### Loop wave (30–90 detik)

1. Hancurkan 55 alien.
2. Layar **WAVE X CLEARED** tampil 1,5 detik.
3. Wave berikutnya dimulai: formasi lebih rendah, gerak lebih cepat, bom
   lebih rapat.

### Loop run (2–10 menit)

1. Mulai dengan 3 nyawa dan skor 0.
2. Kumpulkan 4.000 poin untuk kapal tambahan.
3. Kejar high score.
4. Kalah → layar **GAME OVER** → mulai run baru dengan Enter/Space.

Tidak ada kondisi “menang” akhir; permainan berlanjut tanpa batas sampai
pemain kehabisan nyawa atau formasi menyentuh garis pertahanan.

---

## 5. Kontrol

| Konteks | Tombol | Aksi |
| --- | --- | --- |
| Title | `Enter` / `Space` | Mulai permainan |
| Title | `M` | Mute / unmute |
| Title | `Esc` | Simpan high score lalu keluar |
| Bermain | `A` / `D` atau `←` / `→` | Bergerak |
| Bermain | `Space` (tahan diperbolehkan) | Tembak; hanya satu peluru aktif |
| Bermain | `P` / `Esc` | Pause |
| Bermain | `M` | Mute / unmute |
| Pause | `P` / `Esc` / `Enter` | Lanjut |
| Wave clear | — | Otomatis lanjut setelah 1,5 detik |
| Game over | `Enter` / `Space` (setelah 0,9 detik) | Mulai run baru |

Catatan:

- Pause membekukan seluruh simulasi, bukan hanya visual.
- `Esc` **tidak** keluar dari layar pause; `Esc` di sana melanjutkan game.
- Tidak ada tombol keluar saat bermain; keluar hanya dari title screen atau
  menutup jendela.

---

## 6. Alur State

```
                 Enter / Space
   ┌─────────┐ ───────────────► ┌─────────┐
   │  TITLE  │                  │ PLAYING │
   └─────────┘                  └─────────┘
        │                         │     ▲
        │ Esc                     │     │ P / Esc / Enter
        ▼                         ▼     │
      EXIT                    ┌──────────┐
                              │  PAUSED  │
                              └──────────┘

   PLAYING ── semua alien mati ──► LEVEL CLEAR ── 1,5 dtk ──► PLAYING
                                                                 (wave +1)
   PLAYING ── nyawa habis / alien mencapai garis ──► GAME OVER
   GAME OVER ── Enter / Space ──► PLAYING (run baru)
```

State yang ada di kode: `Title`, `Playing`, `Paused`, `LevelClear`,
`GameOver`.

Perilaku penting:

- **Run baru** (`start_game`) mereset skor, wave ke 1, nyawa ke 3, posisi
  player ke tengah, dan membangun ulang level.
- **Wave baru** (`spawn_level`) mereset alien, shield, bom, peluru, UFO,
  partikel, dan floating text, tetapi **mempertahankan** skor, nyawa, posisi
  player, dan ambang extra ship.
- High score tidak di-reset.

---

## 7. Sistem Gameplay

### 7.1 Player

| Atribut | Nilai |
| --- | --- |
| Nyawa awal | 3 |
| Kecepatan horizontal | 365 px/s |
| Batas gerak | x = 35,5 … 924,5 |
| Ukuran sprite | 39 × 24 px (13 × 8 piksel @ 3 px) |
| Hitbox | x ± 19,5; y = 644 … 668 |
| Peluru aktif | Maksimal 1 |
| Cooldown tembak | 0,24 s (tetap dibatasi oleh peluru aktif) |
| Invulnerability awal | 1,2 s |
| Invulnerability setelah kena | 2,2 s |
| Blink saat invulnerable | 12 Hz |
| Kapal tambahan | Setiap 4.000 poin |

Saat invulnerable, player tidak bisa terkena bom tetapi tetap bisa menembak
dan bergerak. Sprite berkedip agar status ini terbaca.

Saat terkena bom:

1. Partikel hijau meledak di posisi player.
2. Layar berkedip merah (`flash = 1.0`, memudar 2,5/s).
3. Nyawa berkurang 1, invulnerability 2,2 detik, suara `player_hit`.
4. Jika nyawa menjadi 0 → `GameOver`.

### 7.2 Formasi Alien

| Atribut | Nilai |
| --- | --- |
| Formasi | 11 kolom × 5 baris = 55 alien |
| Jarak antar kolom | 50 px |
| Jarak antar baris | 42 px |
| Langkah horizontal | 9 px per step |
| Turun saat menyentuh tepi | 18 px, lalu balik arah |
| Batas tepi | 30 px dari kiri/kanan |
| Posisi awal X | 212 px (formasi 536 px di tengah) |
| Posisi awal Y | 116 px + 12 px per wave, maksimal +60 px |
| Garis kalah | Alien bagian bawah melewati y = 640 |

Komposisi baris:

| Baris | Jenis | Skor | Warna |
| --- | --- | --- | --- |
| 0 | Squid | 30 | Pink |
| 1–2 | Crab | 20 | Cyan |
| 3–4 | Octopus | 10 | Lime |

Total skor bila seluruh formasi dihancurkan: **990 poin** per wave
(11×30 + 22×20 + 22×10).

Setiap alien punya dua frame animasi yang berganti setiap langkah formasi.
Animasi bukan timer terpisah: **gerak formasi dan suara march selalu sinkron**
dengan pergantian frame.

#### Kecepatan formasi

Interval antar langkah dihitung dari wave dan jumlah alien yang tersisa:

```
base     = max(0.58 − 0.04 × (wave − 1), 0.17)
alive    = jumlah alien hidup / 55
interval = max(base × (0.28 + 0.72 × alive), 0.055)
```

Efeknya: formasi bergerak paling lambat saat penuh dan makin cepat saat
tersisa sedikit alien. Wave tinggi menaikkan kecepatan dasar, tetapi ada
batas bawah interval 0,055 detik agar tidak mustahil dimainkan.

| Wave | Interval formasi penuh | Interval saat tersisa 1 alien |
| ---: | ---: | ---: |
| 1 | 0,580 s | 0,162 s |
| 2 | 0,540 s | 0,151 s |
| 3 | 0,500 s | 0,140 s |
| 4 | 0,460 s | 0,129 s |
| 5 | 0,420 s | 0,118 s |
| 6 | 0,380 s | 0,106 s |
| 7 | 0,340 s | 0,095 s |
| 8 | 0,300 s | 0,084 s |
| 9 | 0,260 s | 0,073 s |
| 10 | 0,220 s | 0,062 s |
| 11 | 0,180 s | 0,055 s (clamp) |
| 12+ | 0,170 s | 0,055 s (clamp) |

Catatan: langkah pertama setiap wave selalu memakai timer awal 0,7 detik;
tabel di atas menggambarkan interval steady-state setelahnya.

#### Pergerakan dan kekalahan

Pada setiap step:

1. Ganti frame animasi dan mainkan nada march.
2. Hitung batas kiri/kanan formasi yang masih hidup.
3. Jika langkah berikutnya akan melewati tepi, formasi turun 18 px dan arah
   dibalik **tanpa** bergerak horizontal pada step itu.
4. Jika bagian bawah formasi melewati `PLAYER_Y − 4 = 640`, game over.

Karena alien yang mati tidak lagi dihitung saat menentukan tepi, formasi yang
tersisa di satu sisi bisa bergerak lebih jauh ke arah sisi tersebut.

### 7.3 Proyektil

#### Peluru player

| Atribut | Nilai |
| --- | --- |
| Kecepatan | 920 px/s ke atas |
| Ukuran tabrakan | 4 px lebar (±2), disapu dari posisi lama |
| Posisi lahir | x player, y = 630 |
| Despawn | y ≤ 46 |
| Batas | 1 peluru aktif |

Peluru memakai *swept collision*: kotak dari posisi `y` baru sampai
`y` lama + 12 px, sehingga peluru tidak menembus target pada frame yang
terlambat. Urutan pengecekan tabrakan: **UFO → alien → shield**.

Saat peluru mengenai shield, shield digerus dari **bawah** (sel klasik),
dengan radius 8 px.

#### Bom alien

| Atribut | Nilai |
| --- | --- |
| Sumber | Alien paling bawah di kolom yang dipilih acak |
| Kecepatan | 240 + 12 × wave + acak 0–36 px/s |
| Maksimum di layar | min(2 + wave, 5) |
| Timer spawn awal | 1,2–2,1 s per wave |
| Timer spawn berikutnya | max(1,55 − 0,06 × wave, 0,55) × acak(0,7–1,35) |
| Ukuran tabrakan | ±3 px lebar, disapu dari posisi lama |
| Despawn | y > 712 |

| Wave | Maks. bom | Timer dasar | Kecepatan bom |
| ---: | ---: | ---: | ---: |
| 1 | 3 | 1,49 s | 252–288 px/s |
| 2 | 4 | 1,43 s | 264–300 px/s |
| 3 | 5 | 1,37 s | 276–312 px/s |
| 4 | 5 | 1,31 s | 288–324 px/s |
| 5 | 5 | 1,25 s | 300–336 px/s |
| 6 | 5 | 1,19 s | 312–348 px/s |
| 7 | 5 | 1,13 s | 324–360 px/s |
| 8 | 5 | 1,07 s | 336–372 px/s |
| 9 | 5 | 1,01 s | 348–384 px/s |
| 10 | 5 | 0,95 s | 360–396 px/s |
| 11 | 5 | 0,89 s | 372–408 px/s |
| 12 | 5 | 0,83 s | 384–420 px/s |
| 17+ | 5 | 0,55 s (clamp) | 444–480 px/s |

Bom bisa menghancurkan shield dari **atas** dengan radius 13 px, lebih besar
daripada lubang yang dibuat peluru player (8 px). Ini membuat shield perlahan
terkikis dari dua arah dan mendorong pemain berpindah posisi.

Bom tidak bertabrakan dengan alien lain, hanya dengan player, shield, dan
batas bawah layar.

### 7.4 Shield

| Atribut | Nilai |
| --- | --- |
| Jumlah | 4 bunker |
| Ukuran | 78 × 54 px |
| Grid | 13 kolom × 9 baris, sel 6 × 6 px |
| Posisi Y | 532 px |
| Pusat X | 120, 360, 600, 840 px |
| Radius gerus peluru player | 8 px |
| Radius gerus bom | 13 px |

Bentuk bunker (13 × 9):

```
..XXXXXXXXX..
.XXXXXXXXXXX.
XXXXXXXXXXXXX
XXXXXXXXXXXXX
XXXXXXXXXXXXX
XXXXXXXXXXXXX
XXXX.....XXXX
XXX.......XXX
XX.........XX
```

Setiap sel dihitung sebagai kotak solid. Proyektil mencari sel pertama yang
bertabrakan (peluru dari bawah, bom dari atas), lalu menghapus sel-sel dalam
radius gerus. Shield **dibangun ulang setiap wave baru**, sehingga wave
berikutnya selalu dimulai dengan pertahanan penuh.

Sel digambar dengan sedikit gradasi gelap ke bawah agar bentuknya terbaca
sebagai objek tiga dimensi ringan.

### 7.5 UFO Misteri

| Atribut | Nilai |
| --- | --- |
| Posisi Y | 74 px |
| Ukuran | 48 × 21 px |
| Kecepatan | 150 px/s |
| Arah | Acak, kiri atau kanan |
| Spawn pertama | 12–21 detik setelah wave mulai |
| Spawn berikutnya | 15–25 detik setelah UFO sebelumnya pergi |
| Skor | 50 / 100 / 150 / 200 / 300 (masing-masing peluang sama) |
| Syarat | Tidak ada UFO aktif |

UFO melintas di atas formasi dan tidak menembak. Jika terkena peluru player,
UFO langsung hancur, skor melayang muncul, partikel oranye meletus, dan suara
`invader_hit` dimainkan. UFO yang keluar layar tidak memberi penalti.

### 7.6 Skor dan Progresi

| Sumber | Skor |
| --- | ---: |
| Squid (baris atas) | 30 |
| Crab (baris 2–3) | 20 |
| Octopus (baris 4–5) | 10 |
| UFO | 50–300 |
| Shield hancur | 0 |
| Bom hancur | 0 |

- Skor ditampilkan 6 digit; high score juga 6 digit.
- High score diperbarui langsung saat skor melewatinya di memori.
- Setiap kelipatan **4.000 poin** memberi 1 kapal tambahan. Pengecekan
  memakai `while`, jadi satu lompatan skor besar bisa memberi lebih dari satu
  kapal bila perlu.
- Teks “EXTRA SHIP” muncul di atas player dan jingle wave-clear dimainkan.
- HUD nyawa menampilkan maksimal 6 ikon; nyawa sebenarnya bisa lebih.
- High score disimpan ke `alien26.highscore` saat:
  - game over,
  - wave clear,
  - keluar dari title screen dengan `Esc`.
- High score **tidak** disimpan saat menutup jendela di tengah permainan.

### 7.7 Menang dan Kalah

**Kalah** terjadi bila salah satu kondisi terpenuhi:

1. Nyawa player mencapai 0 setelah terkena bom.
2. Bagian bawah formasi alien melewati `y = 640` (4 px di atas player).

**Menang:** tidak ada ending. Permainan berlanjut wave demi wave sampai
pemain kalah. Tujuan akhirnya adalah high score.

Saat kalah:

- State berubah ke `GameOver`, timer mulai dari 0.
- Flash merah dan suara `game_over` diputar.
- High score langsung disimpan.
- Setelah 0,9 detik, prompt restart muncul berkedip.
- `Enter` / `Space` memulai run baru dari wave 1.

### 7.8 Kurva Kesulitan

Kesulitan naik lewat empat kanal yang saling melengkapi:

1. **Kecepatan formasi** naik tiap wave dan saat alien menipis.
2. **Posisi awal formasi** turun 12 px per wave (maksimal 60 px), sehingga
   jarak ke garis kalah lebih pendek.
3. **Tekanan bom** naik lewat jumlah maksimum bom, timer spawn yang lebih
   pendek, dan kecepatan bom yang lebih tinggi.
4. **Shield** tidak terbawa antar wave; pemain harus bertahan dengan shield
   yang masih utuh di wave berjalan.

Batas atas sengaja dipasang:

- Interval formasi minimum 0,055 s.
- Maksimum bom 5.
- Timer bom minimum 0,55 s.
- Offset awal formasi maksimum 60 px.

Tanpa batas ini, wave tinggi akan berubah dari “sulit” menjadi “mustahil”.

---

## 8. Game Feel dan Umpan Balik

| Kejadian | Umpan balik visual | Umpan balik audio |
| --- | --- | --- |
| Player menembak | Peluru putih dengan glow tipis | Sweep square 1400→380 Hz |
| Alien terkena | Ledakan 16 partikel warna alien, teks skor melayang | Noise explosion |
| UFO terkena | Ledakan 22 partikel oranye, teks skor | Noise explosion |
| Shield terkena | 5 partikel hijau | Noise explosion |
| Player terkena | 28 partikel hijau, layar berkedip merah, blink 2,2 s | Sweep sine turun |
| Formasi melangkah | Frame animasi berganti | Nada march 4 nada |
| Wave selesai | Overlay “WAVE X CLEARED” | Arpeggio naik |
| Extra ship | Teks “EXTRA SHIP” | Arpeggio naik |
| Game over | Panel gelap + teks merah | Arpeggio turun |

Prinsip tambahan:

- **Tidak ada screen shake.** Getaran layar sengaja dihindari agar posisi
  proyektil tetap mudah dibaca.
- **Flash merah singkat** (alpha maksimal 0,22) menandai kerusakan tanpa
  menyilaukan.
- **Partikel** memakai drag 2,8/s dan hidup 0,25–0,75 detik, cukup untuk
  terasa “pop” tanpa menutupi lapangan.
- **Floating text** naik 28 px/s selama 1 detik.
- **Scanline** digambar paling akhir sebagai lapisan CRT tipis.
- **Delta time** dibatasi maksimal 1/30 detik agar frame yang tersendat tidak
  membuat peluru atau bom menembus target.

---

## 9. Presentasi Visual

### 9.1 Resolusi dan Jendela

- Layar virtual: **960 × 720** (rasio 4:3).
- Semua koordinat gameplay memakai ruang virtual ini.
- `high_dpi: true` dan jendela tidak resizable.
- Di Windows, `fit_window()` menghitung ukuran fisik berdasarkan DPI, lalu
  memusatkan jendela di area kerja desktop (menghindari taskbar).
- Pada display 125%, jendela menjadi 1200 × 900 piksel fisik sementara game
  tetap menggambar dalam 960 × 720 unit logis.
- Karena sprite dibuat dari persegi (bukan tekstur), pembesaran 1,25× tetap
  tajam tanpa interpolasi tekstur.
- Di platform non-Windows, ukuran diminta lewat `request_new_screen_size`.

### 9.2 Palet

Palet bernuansa neon di atas latar luar angkasa gelap.

| Elemen | RGB | Hex (approx.) |
| --- | --- | --- |
| Latar belakang | 4, 5, 8 | `#040508` |
| Player | 102, 255, 140 | `#66FF8C` |
| Shield | 89, 242, 128 | `#59F280` |
| Squid | 242, 102, 191 | `#F266BF` |
| Crab | 102, 217, 255 | `#66D9FF` |
| Octopus | 204, 242, 102 | `#CCF266` |
| UFO | 255, 115, 64 | `#FF7340` |
| Bom | 255, 115, 77 | `#FF734D` |
| Peluru | 224, 255, 255 | `#E0FFFF` |
| Label HUD | 128, 158, 199 | `#809EC7` |
| Nilai HUD | 230, 247, 255 | `#E6F7FF` |
| High score | 242, 199, 82 | `#F2C752` |
| Wave | 115, 230, 242 | `#73E6F2` |
| Game over | 255, 89, 107 | `#FF596B` |
| Pause | 153, 255, 179 | `#99FFB3` |

Latar memakai `clear_background` biru-hitam sangat gelap; bintang dan
scanline memberi kedalaman tanpa mengganggu kontras.

### 9.3 Sprite

Semua sprite didefinisikan sebagai ASCII art di `src/sprites.rs`:
`X` = piksel menyala, `.` = transparan. Renderer `draw_pixels` menggambar
setiap karakter sebagai persegi.

| Sprite | Grid | Ukuran @ 3 px | Frame |
| --- | --- | --- | --- |
| Squid | 8 × 8 | 24 × 24 | 2 |
| Crab | 11 × 8 | 33 × 24 | 2 |
| Octopus | 12 × 8 | 36 × 24 | 2 |
| Player | 13 × 8 | 39 × 24 | 1 |
| UFO | 16 × 7 | 48 × 21 | 1 |
| Bom | 3 × 5 | 9 × 15 | 1 |

Tambahan visual:

- Alien dan player diberi kotak glow transparan di belakang sprite.
- Peluru punya inti putih 3 px dengan glow 10 px.
- Bom bergoyang horizontal (sine, ±2 px) dan punya glow oranye.
- Shield digambar per sel dengan gradasi gelap ke bawah.

### 9.4 Efek Latar

- **Starfield:** 110 bintang acak, ukuran 1–2,6 px, kecepatan twinkle
  0,6–2,2, fase acak. Warna biru-putih dengan alpha 0,6.
- **Scanline:** garis gelap setinggi 2 px setiap 4 px, alpha 0,07, digambar
  setelah semua elemen termasuk overlay.
- **Flash:** seluruh layar diberi lapisan merah dengan alpha `flash × 0,22`.

### 9.5 Layar dan Overlay

Teks HUD dan overlay memakai font bawaan macroquad, sementara semua elemen
gameplay memakai sprite piksel. Ukuran teks berkisar 14–96 px agar hierarki
informasi tetap jelas.

#### Title screen

- Judul “ALIEN 26” ukuran 96 px dengan bayangan offset 6 px.
- Subjudul “A SPACE INVADERS TRIBUTE”.
- Showcase tiga alien beserta nilai poin, bergoyang horizontal ±10 px.
- Prompt “PRESS ENTER TO START” berkedip 2 Hz.
- Daftar kontrol dan high score.
- Status suara di bagian bawah.

#### HUD

- Kiri atas: label `SCORE` dan nilai 6 digit.
- Tengah atas: `HI-SCORE` 6 digit, warna emas.
- Kanan atas: `WAVE` 2 digit, warna cyan.
- Garis pemisah tipis di bawah HUD.
- Kiri bawah: label `LIVES` dan ikon kapal (maksimal 6).
- Kanan bawah: status mute.

#### Pause

- Latar diredupkan (alpha 0,55).
- Teks “PAUSED” 62 px dan “PRESS P TO RESUME” 22 px.

#### Wave clear

- Latar diredupkan (alpha 0,35).
- Teks “WAVE X CLEARED” 52 px dan “GET READY…” 22 px.
- Otomatis lanjut setelah 1,5 detik.

#### Game over

- Latar diredupkan (alpha 0,5).
- Panel hitam semi-transparan 560 × 320 px di tengah, alpha 0,55.
- Bayangan panel offset 6 px, alpha 0,32.
- Border merah 2 px dan garis dalam tipis.
- Teks “GAME OVER” 72 px, final score 27 px, high score 21 px.
- Prompt restart berkedip setelah 0,9 detik.

---

## 10. Audio

Seluruh suara disintesis saat startup menjadi WAV 16-bit mono, 22.050 Hz,
lalu dimuat ke memori. Tidak ada file audio di repo.

| Suara | Sintesis | Detail | Volume main |
| --- | --- | --- | ---: |
| March | Square note | 150 / 135 / 120 / 105 Hz, 75 ms per nada, loop 4 nada | 0,55 |
| Shoot | Square sweep | 1400 → 380 Hz, 120 ms, decay 1,3 | 0,70 |
| Invader hit | Noise low-pass + thump | 85 Hz thump, 220 ms | 0,80 |
| Player hit | Sine sweep | 360 → 55 Hz, 600 ms, decay 1,4 | 0,90 |
| Wave clear | Square arpeggio | C5–E5–G5–C6 (523,25 / 659,25 / 783,99 / 1046,5 Hz), 90 ms/nada | 0,80 |
| Game over | Square arpeggio | G4–E4–C4–G3 (392 / 329,63 / 261,63 / 196 Hz), 180 ms/nada | 0,90 |

Catatan desain:

- Nada march dimainkan **setiap langkah formasi**, sehingga tempo musik
  otomatis mengikuti kesulitan. Ini adalah inti dari rasa “arcade klasik”.
- `M` mematikan semua suara, termasuk march. Status mute hanya berlaku selama
  sesi dan tidak disimpan ke disk.
- Volume per efek diatur saat pemanggilan `play_sound`; tidak ada mixer UI.

---

## 11. Arsitektur Teknis

### 11.1 Modul

| File | Tanggung jawab |
| --- | --- |
| `src/main.rs` | Konfigurasi jendela, `fit_window()`, main loop, delta time |
| `src/game.rs` | State, simulasi, tabrakan, skor, render, overlay |
| `src/sprites.rs` | Data ASCII sprite dan renderer piksel |
| `src/audio.rs` | Sintesis WAV dan pemutaran suara |
| `src/rng.rs` | Xorshift RNG tanpa crate eksternal |

### 11.2 Model Data Utama

- `Game`: seluruh state permainan.
- `Player`: posisi, nyawa, cooldown, invulnerability.
- `Alien`: jenis, kolom, baris, status hidup.
- `Bullet`: posisi peluru tunggal.
- `Bomb`: posisi, kecepatan vertikal, fase goyangan.
- `Ufo`: posisi, arah, nilai skor.
- `Bunker`: posisi dan grid sel hidup/mati.
- `Particle`, `FloatText`, `Star`: efek visual.
- `Sfx`: kumpulan `Sound` opsional dan status mute.

### 11.3 Urutan Update Saat Bermain

1. Baca input gerak dan clamp posisi player.
2. Kurangi cooldown tembak dan timer invulnerability.
3. Tembak bila `Space` ditahan, tidak ada peluru, dan cooldown habis.
4. Update formasi alien (step, turun, cek garis kalah).
5. Spawn bom bila timer habis dan slot tersedia.
6. Update peluru dan cek tabrakan UFO → alien → shield.
7. Update bom dan cek tabrakan player → shield → despawn.
8. Update UFO dan timer spawn.
9. Update partikel dan floating text.
10. Bila semua alien mati, masuk `LevelClear`.

Urutan ini penting: hit alien diproses sebelum bom agar umpan balik tembakan
terasa langsung, sementara kondisi wave clear baru dievaluasi setelah seluruh
simulasi dan efek pada frame tersebut selesai. Dengan begitu, bom yang sudah
jatuh tetap sempat diselesaikan sebelum layar berganti.

### 11.4 Model Tabrakan

- Semua tabrakan memakai AABB sederhana.
- Proyektil memakai *swept rectangle* dari posisi sebelumnya ke posisi baru
  untuk mencegah tunneling saat frame lambat.
- Shield memakai grid sel; `probe` memilih sel pertama yang bertabrakan
  (paling bawah untuk peluru, paling atas untuk bom), lalu `carve` menghapus
  sel dalam radius lingkaran.
- Tabrakan peluru diperiksa dalam urutan UFO → alien → shield; yang pertama
  kena langsung menghabiskan peluru.
- Tabrakan bom diperiksa terhadap player lebih dulu, lalu shield.
- Player memiliki invulnerability timer yang membuat bom diabaikan saat aktif.

### 11.5 Persistensi dan RNG

- High score: file teks `alien26.highscore`, berisi satu bilangan `u32`.
  Dibaca saat startup; nilai rusak/kosong dianggap 0.
- Penulisan memakai `std::fs::write`, error diabaikan agar game tidak crash
  bila direktori tidak bisa ditulis.
- RNG: xorshift 64-bit dengan seed dari waktu sistem (nanosecond). Fungsi
  `range`, `below`, dan `chance` digunakan untuk bintang, UFO, bom, dan
  partikel.

### 11.6 Performa

Beban maksimum per frame kira-kira:

- 55 alien,
- 1 peluru,
- 5 bom,
- 4 shield × 117 sel = 468 sel,
- 110 bintang,
- partikel jangka pendek.

Jumlah ini sangat kecil untuk CPU/GPU modern. Game tidak memakai tekstur,
shader kustom, atau alokasi berat per frame selain `Vec` partikel/teks yang
dibersihkan secara berkala.

---

## 12. Tuning dan Rasional

| Perubahan | Sebelum | Sekarang | Alasan |
| --- | ---: | ---: | --- |
| Kecepatan player | 330 | 365 px/s | Menghindari bom terasa lebih adil |
| Kecepatan peluru | 780 | 920 px/s | Mengurangi rasa “peluru lambat” |
| Cooldown tembak | 0,32 | 0,24 s | Respons lebih snappy, tetap dibatasi 1 peluru |
| Extra ship | 5.000 | 4.000 | Reward lebih cepat dalam sesi singkat |
| Jeda wave clear | 1,9 | 1,5 s | Menjaga momentum |
| UFO pertama | 15–26 | 12–21 s | Memberi alasan menembak ke atas lebih awal |
| UFO berikutnya | 18–30 | 15–25 s | Frekuensi bonus lebih terasa |
| Kecepatan UFO | 135 | 150 px/s | Target bergerak lebih menantang |
| March base | 0,62 | 0,58 s | Tempo lebih hidup |
| Timer bom awal | 1,4–2,4 | 1,2–2,1 s | Tekanan awal sedikit naik |
| Interval bom | 1,65 − 0,07×wave | 1,55 − 0,06×wave | Kurva lebih landai di wave tinggi |
| Maksimum bom | 6 | 5 | Mencegah bullet-hell |
| Kecepatan bom | 235 + 14×wave | 240 + 12×wave | Sedikit lebih cepat di awal, lebih terkendali di akhir |

Prinsip tuning:

- **Buff pemain dulu, bukan nerf musuh.** Respons input adalah prioritas.
- **Batasi kepadatan proyektil musuh.** Lebih baik bom cepat daripada bom
  terlalu banyak.
- **Hadiah harus terlihat.** UFO dan extra ship memberi alasan mengambil
  risiko, bukan sekadar bertahan.

---

## 13. Kriteria Penerimaan / QA Checklist

### Fungsional

- [ ] Game bisa dijalankan dengan `cargo run` dan `cargo run --release`.
- [ ] Title screen muncul dan `Enter`/`Space` memulai permainan.
- [ ] Player bergerak dengan A/D dan panah, tidak keluar layar.
- [ ] Hanya satu peluru aktif; menahan Space menembak lagi setelah peluru
      hilang dan cooldown selesai.
- [ ] Formasi 5 × 11 bergerak, beranimasi, turun saat menyentuh tepi, dan
      semakin cepat saat alien berkurang.
- [ ] Peluru menghancurkan alien, UFO, dan shield.
- [ ] Bom menghancurkan shield, melukai player, dan hilang di bawah layar.
- [ ] Shield dibangun ulang setiap wave baru.
- [ ] UFO muncul, melintas, bisa ditembak, dan memberi skor 50–300.
- [ ] Skor alien 30/20/10 sesuai jenis.
- [ ] Extra ship diberikan setiap 4.000 poin.
- [ ] Wave clear muncul 1,5 detik lalu wave berikutnya lebih sulit.
- [ ] Game over terjadi saat nyawa habis atau alien mencapai garis.
- [ ] Panel game over menampilkan skor akhir dan high score.
- [ ] Restart mereset run tetapi mempertahankan high score.
- [ ] High score bertahan setelah aplikasi ditutup dan dibuka lagi.
- [ ] Pause membekukan simulasi dan bisa dilanjutkan.
- [ ] Mute mematikan semua suara, termasuk march.
- [ ] Jendela 960 × 720 logical tampil tajam di display high-DPI dan tidak
      tertutup taskbar.

### Kualitas

- [ ] `cargo fmt --all` bersih.
- [ ] `cargo clippy --all-targets -- -D warnings` bersih.
- [ ] Tidak ada panic saat bermain, pause, wave clear, atau game over.
- [ ] Tidak ada kebocoran memori yang terlihat dari partikel/teks yang terus
      bertambah.
- [ ] Layout HUD, shield, player, dan formasi tidak saling tumpang tindih
      secara mengganggu.

### Skenario uji manual

1. Mulai game, hancurkan seluruh formasi tanpa terkena bom → cek wave clear
   dan shield baru.
2. Biarkan alien mencapai garis bawah → cek game over.
3. Kumpulkan 4.000 poin → cek teks “EXTRA SHIP” dan ikon nyawa bertambah.
4. Tembak UFO dari arah berlawanan → cek skor melayang dan partikel.
5. Biarkan bom mengenai shield dari atas dan peluru mengenai shield dari
   bawah → cek bentuk gerusan berbeda.
6. Pause, mute, resume, lalu mati → cek status mute dan high score.
7. Restart dari game over → cek skor 0, wave 1, nyawa 3, high score tetap.

---

## 14. Di Luar Lingkup / Ide Masa Depan

Belum termasuk dalam build saat ini:

- Power-up (rapid fire, double shot, repair shield, slow-motion).
- Mode 2 pemain (bergantian atau co-op).
- Boss wave atau jenis alien tambahan.
- Dukungan gamepad, touch, atau mouse.
- Menu pengaturan (volume, toggle scanline, toggle flash).
- Tabel leaderboard lokal selain satu high score.
- Build WebAssembly untuk browser.
- Pixel font khusus untuk teks HUD.
- Mode aksesibilitas (pengurangan flash, palet colorblind).
- Simpan high score saat jendela ditutup atau setiap kali rekor berubah.
- Attract mode / demo otomatis di title screen.

Ide-ide ini sengaja ditunda agar scope tetap kecil dan build saat ini bisa
diselesaikan dengan rapi.

---

## 15. Lampiran: Konstanta Utama

Berikut konstanta yang paling memengaruhi feel dan keseimbangan. Semuanya
berada di bagian atas `src/game.rs` kecuali disebut lain.

| Konstanta | Nilai | Fungsi |
| --- | ---: | --- |
| `WIDTH` | 960 | Lebar layar virtual |
| `HEIGHT` | 720 | Tinggi layar virtual |
| `COLS` | 11 | Jumlah kolom alien |
| `ROWS` | 5 | Jumlah baris alien |
| `ALIEN_SX` | 50 | Jarak antar kolom |
| `ALIEN_SY` | 42 | Jarak antar baris |
| `ALIEN_PX` | 3 | Ukuran piksel sprite alien |
| `ALIEN_STEP` | 9 | Langkah horizontal formasi |
| `ALIEN_DROP` | 18 | Turun saat menyentuh tepi |
| `EDGE` | 30 | Batas tepi kiri/kanan |
| `PLAYER_PX` | 3 | Ukuran piksel sprite player |
| `PLAYER_Y` | 644 | Posisi vertikal player |
| `PLAYER_HALF_W` | 19,5 | Setengah lebar hitbox player |
| `PLAYER_SPEED` | 365 | Kecepatan gerak player (px/s) |
| `BULLET_SPEED` | 920 | Kecepatan peluru (px/s) |
| `BUNKER_CELL` | 6 | Ukuran sel shield |
| `BUNKER_COLS` | 13 | Kolom sel shield |
| `BUNKER_ROWS` | 9 | Baris sel shield |
| `BUNKER_W` | 78 | Lebar shield |
| `BUNKER_Y` | 532 | Posisi atas shield |
| `UFO_Y` | 74 | Posisi vertikal UFO |
| `UFO_W` | 48 | Lebar UFO |
| `UFO_H` | 21 | Tinggi UFO |
| `EXTRA_SHIP_EVERY` | 4.000 | Ambang poin kapal tambahan |
| `HIGH_SCORE_FILE` | `alien26.highscore` | Nama file high score |

Nilai yang ditanam langsung di logika (bukan konstanta global):

| Nilai | Lokasi | Fungsi |
| --- | --- | --- |
| 0,24 s | tembak | Cooldown antar tembakan |
| 1,2 s | `start_game` | Invulnerability awal |
| 2,2 s | tabrakan bom | Invulnerability setelah kena |
| 0,58 / 0,04 / 0,17 / 0,055 | `step_interval` | Kurva kecepatan formasi |
| 240 / 12 / 36 | `spawn_bombs` | Kecepatan bom |
| 1,55 / 0,06 / 0,55 / 0,7–1,35 | `spawn_bombs` | Timer spawn bom |
| 5 | `spawn_bombs` | Maksimum bom |
| 12–21 s / 15–25 s | UFO | Timer spawn |
| 150 | UFO | Kecepatan horizontal |
| 50–300 | UFO | Tabel skor |
| 8 / 13 | shield | Radius gerus peluru / bom |
| 640 | formasi | Garis kalah |
| 0,9 s | game over | Jeda sebelum prompt restart |
| 1,5 s | wave clear | Durasi overlay |
| 1/30 | `main.rs` | Batas delta time |

---

*Dokumen ini adalah living document. Bila angka tuning di `src/game.rs`
berubah, perbarui tabel dan kurva di atas agar GDD tetap sesuai dengan build.*
