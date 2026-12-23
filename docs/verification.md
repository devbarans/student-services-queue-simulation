# Doğrulama kaydı

**2 Aralık 2026** · macOS Apple Silicon, Xcode 26.3, iPhone 17 Pro Simulator (iOS 26.3)

| Kontrol | Sonuç |
| --- | --- |
| `cargo test --locked --offline` | 9 test geçti. FIFO 0/3/4 dakika, ek gişe vardiyası, belge yönlendirmesi, ayrılma, kapanış, güven aralığı, tohumla tekrarlanabilirlik, girdi sınırları ve öğle vardiyası doğrulandı. |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Geçti. |
| 30 tekrarlı CLI deneyi | Varsayılan çıktılar Rust kitaplığına geçişten önce ve sonra dosya bazında aynı. Tohum 20261202. |
| Swift–Rust | 4 XCTest geçti. Her iki hızda 3 ortalama, 3 eşik oranı, 8 saat etiketi ve 24 saatlik kuyruk değeri CLI CSV çıktısıyla karşılaştırıldı. Sayısal tolerans 0,000001. Geçersiz girdi, yeniden çalıştırma, gişe sayısı değişikliği ve hesaplama hatası denendi. |
| Xcode Simulator UI | 1 XCTest geçti. Varsayılan değerler gösterildi. Hız 0 girilince hata çıktı. 50 girilince tablo ve grafik güncellendi. 37’ye dönünce ilk sonuçlar geri geldi. |
| iPhone Release derlemesi | `generic/platform=iOS` için imzasız derleme geçti. Xcode cihaz listesinde bağlı iPhone görünmediği için fiziksel cihazda çalıştırma yapılmadı. |

## 3 Aralık 2026 tekrar kontrolü

**3 Aralık 2026** · macOS 15.8 Apple Silicon, Xcode 26.3, Rust 1.87, iPhone 15 Pro Simulator (iOS 17.0)

| Kontrol | Sonuç |
| --- | --- |
| `cargo test --locked` | 9 test geçti. |
| `cargo clippy --locked --all-targets -- -D warnings` | Geçti. |
| 30 tekrarlı CLI deneyi | S0, S1 ve S2 ortalamaları 5,86, 3,59 ve 7,94 dakika. Aşağıdaki kontrol değerleriyle aynı. |
| `xcodebuild … test` | 4 birim testi ve 1 arayüz testi geçti. |
| Ölçek denemesi | 10.000 tekrarla (3 düzen × 3 sabır varsayımı, 90.000 benzetim günü) çalışma yaklaşık 1,3 saniye sürdü. S0 ortalaması 5,62 dakika, 30 tekrarlı deneyin %95 güven aralığı (5,10–6,61) içinde. |

## 23 Aralık 2026 kontrolü

**23 Aralık 2026** · Tekrar sayısı girdi oldu, varsayılan deney 1000 tekrara çıkarıldı. iPhone 17 (iOS 26.3) ve iPhone SE (3. nesil) Simulator

| Kontrol | Sonuç |
| --- | --- |
| `cargo test --locked` | 10 test geçti. |
| `cargo clippy --locked --all-targets -- -D warnings` | Geçti. |
| 30 tekrarla karşılaştırma | `--replications 30` çıktıları önceki 30 tekrarlı deneyle dosya bazında aynı. Yalnızca `run_config.toml` biçimi farklı. |
| 1000 ve 10.000 tekrar | S0 ortalaması 5,63 ve 5,62 dakika, %95 güven aralığı yarı genişliği 0,12 ve 0,04 dakika. |
| `xcodebuild … test` | 4 birim testi iPhone 17’de, 1 arayüz testi iPhone SE’de geçti. |

## Deney kontrol değerleri

Aşağıdaki oranlar 15 dakikadan fazla bekleyen hizmet başlangıçlarının yüzdesidir. Kuyruk sütunu 11.00–12.00 için zaman ağırlıklı ortalama öğrenci sayısını gösterir.

| Tekrar | Öğrenci/saat | Senaryo | Ort. bekleme (dk) | 15 dk üzeri | Saatlik kuyruk |
| --- | --- | --- | --- | --- | --- |
| 30 | 37 | S0 | 5,86 | %12,41 | 6,08 |
| 30 | 37 | S1 | 3,59 | %3,33 | 2,68 |
| 30 | 37 | S2 | 7,94 | %19,24 | 6,97 |
| 30 | 50 | S0 | 7,76 | %17,43 | 10,20 |
| 30 | 50 | S1 | 5,42 | %8,32 | 6,32 |
| 30 | 50 | S2 | 9,21 | %21,76 | 10,61 |
| 1000 | 37 | S0 | 5,63 | %11,26 | 5,88 |
| 1000 | 37 | S1 | 3,50 | %3,40 | 2,70 |
| 1000 | 37 | S2 | 8,07 | %20,77 | 6,78 |
| 1000 | 50 | S0 | 8,00 | %18,79 | 10,14 |
| 1000 | 50 | S1 | 5,55 | %9,42 | 6,29 |
| 1000 | 50 | S2 | 9,86 | %23,99 | 10,40 |

## Yeniden çalıştırma

```sh
cargo test --locked
cargo run --release --locked -- config/demo.toml results/demo
cargo run --release --locked -- --demo 50 2 results/rate-50
cargo run --release --locked -- --replications 30 config/demo.toml results/rep-30
xcrun simctl list devices available
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \
  -destination 'platform=iOS Simulator,id=SIMULATOR_UDID' \
  -derivedDataPath "$(mktemp -d /tmp/queue-demo.XXXXXX)" \
  -parallel-testing-enabled NO test
```

Fiziksel iPhone testi için cihazı bağla, Xcode’da imzalama takımını seç ve `DEVICE_UDID` alanına Xcode’un gösterdiği cihaz kimliğini gir.

```sh
rustup target add aarch64-apple-ios
xcrun devicectl list devices
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \
  -destination 'platform=iOS,id=DEVICE_UDID' -allowProvisioningUpdates test
```
