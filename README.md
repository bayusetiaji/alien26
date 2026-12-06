# ALIEN 26

Sebuah penghormatan kecil dan mandiri untuk *Space Invaders*, ditulis dalam
Rust dengan [macroquad](https://macroquad.rs/).

Semua digambar dengan bentuk primitif dan efek suara yang dihasilkan secara
prosedural — tidak ada file aset yang perlu dikelola.

Lihat [GDD.md](GDD.md) untuk dokumen desain game selengkapnya.

## Menjalankan

```sh
cargo run --release
```

`cargo run` (debug) juga bisa; profil dev diatur agar permainan tetap mulus
sekaligus mudah di-debug.

## Kontrol

| Tombol | Aksi |
| --- | --- |
| `A` / `D` atau `←` / `→` | Bergerak |
| `Space` | Menembak |
| `P` / `Esc` | Pause / lanjut |
| `M` | Mute / unmute |
| `Enter` | Mulai / ulang |

## Yang ada di dalam game

- Formasi alien 5 × 11 yang berbaris, makin cepat saat formasi menipis, dan
  turun satu baris setiap kali menyentuh tepi
- Tiga jenis alien dengan dua frame animasi dan nilai poin klasik
  (30 / 20 / 10)
- Shield yang bisa hancur, terkikis oleh tembakan pemain maupun bom musuh
- UFO misteri sebagai bonus yang melintas di bagian atas layar
- Bom musuh dengan beberapa tingkat kesulitan per wave
- Kapal tambahan setiap 4.000 poin
- High score persisten (`alien26.highscore`)
- Presentasi retro tanpa screen shake: sprite piksel, medan bintang, scanline,
  ledakan partikel, dan skor melayang
- Efek suara 8-bit yang disintesis secara prosedural, termasuk loop march
  empat nada klasik

## Struktur kode

| File | Fungsi |
| --- | --- |
| `src/main.rs` | Setup jendela dan main loop |
| `src/game.rs` | State game, simulasi, tabrakan, dan rendering |
| `src/sprites.rs` | Sprite pixel-art ASCII dan renderer sprite |
| `src/audio.rs` | Sintesis WAV di memori dan pemutaran suara |
| `src/rng.rs` | RNG xorshift kecil untuk keacakan game |

Tuning gameplay (kecepatan gerak, fire rate, tempo march, tekanan bom, timing
UFO, dan reward skor) berada di konstanta di bagian atas `src/game.rs`.
