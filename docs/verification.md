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

## Deney kontrol değerleri

Aşağıdaki oranlar 15 dakikadan fazla bekleyen hizmet başlangıçlarının yüzdesidir. Kuyruk sütunu 11.00–12.00 için zaman ağırlıklı ortalama öğrenci sayısını gösterir.

| Öğrenci/saat | Senaryo | Ort. bekleme (dk) | 15 dk üzeri | Saatlik kuyruk |
| --- | --- | --- | --- | --- |
| 37 | S0 | 5,86 | %12,41 | 6,08 |
| 37 | S1 | 3,59 | %3,33 | 2,68 |
| 37 | S2 | 7,94 | %19,24 | 6,97 |
| 50 | S0 | 7,76 | %17,43 | 10,20 |
| 50 | S1 | 5,42 | %8,32 | 6,32 |
| 50 | S2 | 9,21 | %21,76 | 10,61 |

## Yeniden çalıştırma

```sh
cargo test --locked
cargo run --release --locked -- config/demo.toml results/demo
cargo run --release --locked -- --demo 50 2 results/rate-50
xcrun simctl list devices available
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \\
  -destination 'platform=iOS Simulator,id=SIMULATOR_UDID' \\
  -derivedDataPath "$(mktemp -d /tmp/queue-demo.XXXXXX)" \\
  -parallel-testing-enabled NO test
```

Fiziksel iPhone testi için cihazı bağla, Xcode’da imzalama takımını seç ve `DEVICE_UDID` alanına Xcode’un gösterdiği cihaz kimliğini gir.

```sh
rustup target add aarch64-apple-ios
xcrun devicectl list devices
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \\
  -destination 'platform=iOS,id=DEVICE_UDID' -allowProvisioningUpdates test
```
