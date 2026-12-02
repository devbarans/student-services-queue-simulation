# Öğrenci İşleri Kuyruğu Benzetimi

Bu proje, kayıt haftasında öğrenci işleri kuyruğunun gün içinde nasıl değiştiğini ve farklı gişe düzenlerinin beklemeye etkisini inceler. Ayrık olay benzetimi, istatistiksel özetler, CSV çıktıları ve SVG grafikler Rust ile üretilir.

**Araştırma sorusu.** En yoğun saat diliminde bir ek gişe açmak, ortalama öğrenci beklemesini 15 dakikanın altına indirir mi?

| Senaryo | Uygulama |
| --- | --- |
| S0 | Mevcut gişe takvimi ve geliş sırasına göre ortak kuyruk |
| S1 | En yüksek geliş hızına sahip dilimde bir ek gişe |
| S2 | En az iki gişe açıkken bir gişenin belge işlemlerine ayrılması |

## Kurulum ve çalıştırma

Rust ve Cargo kurulu olmalıdır. Komutları `Cargo.toml` dosyasının bulunduğu proje klasöründe çalıştır.

```sh
cargo test --locked
cargo run --release --locked
```

İlk derlemede Cargo bağımlılıkları indirir. Program varsayılan olarak `config/demo.toml` dosyasını okur ve sonuçları `results/demo/` klasörüne yazar. macOS’te sonuç sayfasını şu komutla açabilirsin.

```sh
open results/demo/report.html
```

Farklı bir girdi veya ayrı bir çıktı klasörü kullanmak için iki yolu komuttan geçir.

```sh
cargo run --release --locked -- config/demo.toml results/check
```

## Veri ve varsayımlar

Paketin örnek girdileri **sentetiktir**. Varsayılan deney 30 benzetim günü ve sabit bir rassal sayı tohumu kullanır. Her üç senaryoda aynı günün geliş ve hizmet girdileri kullanılır. Karşılaştırma için günlük ortalama bekleme ve S0’a göre eşleştirilmiş fark %95 güven aralığıyla verilir.

Gözlem yapacaksan [ziyaret şablonunu](data/observation_template.csv) ve [gişe şablonunu](data/staffing_template.csv) kullan. Gözlemlerden hesapladığın saatlik geliş hızlarını, işlem türü oranlarını, hizmet sürelerini ve gişe takvimini ayrı bir TOML dosyasına yaz. [Gözlem kılavuzu](docs/observations.md) ve [model tanımı](docs/model.md) alanları ve hesapları açıklar.

## Sonuç dosyaları

| Dosya | İçerik |
| --- | --- |
| `report.html` | Senaryo tablosu, 15 dakika hedefi ve saatlik kuyruk ve işlem türü grafikleri |
| `scenario_summary.csv` | Güven aralıkları, P90, uzun bekleme ve ayrılma oranları, gişe kullanımı |
| `replication_metrics.csv` | Her benzetim günü için ayrı sonuçlar |
| `hourly_queue.csv` | Saat dilimine göre zaman ağırlıklı kuyruk uzunluğu |
| `patience_sensitivity.csv` | Öğrenci sabrı varsayımı değiştiğinde bekleme ve ayrılma |
| `queue_by_time.svg` ve `wait_by_request.svg` | Saatlik kuyruk ve işlem grubuna göre bekleme grafikleri |
| `run_config.toml` | Çalıştırmada kullanılan parametreler |

## Kodu okuma sırası

1. `src/config.rs` girdi dosyasını okur ve bir günün rassal öğrenci kayıtlarını üretir.
2. `src/model.rs` olaylara göre saati ilerletir ve geliş, hizmet, kuyruktan ayrılma ile gişe değişikliklerini işler.
3. `src/experiment.rs` senaryoları aynı gün girdileriyle çalıştırır ve istatistikleri hesaplar.
4. `src/report.rs` sonuç sayfasını ve grafikleri üretir.

## Örnek deney sonuçları

30 tekrarlı sentetik deneyde S0, S1 ve S2 için ortalama bekleme sırasıyla **5,86**, **3,59** ve **7,94 dakika**. Mevcut düzen 15 dakika ortalama hedefini karşılıyor. S1’de hizmete başlayanlar arasında 15 dakikayı aşanların oranı **%12,41’den %3,33’e** düşüyor.

## iPhone uygulaması

**Hızlı başlatma.** Mac’te Xcode, bir iOS Simulator ve Rust kuruluysa proje kökündeki [`run-ios-demo.command`](run-ios-demo.command) dosyasına Finder’da çift tıkla. Başlatıcı uygun Simulator’ı seçer, gerekirse Rust hedefini kurar, uygulamayı derler ve çalıştırır. İlk kurulum bağımlılıkları indirmek için internet bağlantısı gerektirebilir. Terminalden aynı başlatıcıyı `./run-ios-demo.command` ile çalıştırabilirsin.

### Xcode ile açma

Uygulama iOS 17 ve üzerinde çalışır. Xcode’da **QueueDemo** şemasını aç. Rust kitaplığını Xcode derler ve uygulamaya statik olarak bağlar. İlk derleme Cargo bağımlılıklarını indirebilir. Uygulamanın çalışması için internet bağlantısı gerekmez.

```sh
rustup target add aarch64-apple-ios-sim   # Apple Silicon Simulator
# rustup target add x86_64-apple-ios     # Intel Simulator
# rustup target add aarch64-apple-ios    # Fiziksel iPhone
open ios/QueueDemo.xcodeproj
```

Xcode’da bir iPhone Simulator seçip **Run** ile aç. Fiziksel iPhone kullanacaksan **Signing & Capabilities** bölümünde kendi geliştirme takımını seç, ardından cihazı hedef olarak seç.

### Varsayılan ve yüksek talep deneyleri

1. Uygulamayı aç. İlk sonuçlar 11.00–12.00 için saatte 37 öğrenci ve 2 normal gişeyle hesaplanır. Tablo ve grafik üzerinden S0 ile S1’i karşılaştırabilirsin.
2. **Öğrenci/saat** alanını **50** yap, gişe sayısını 2 bırak. **Benzetimi çalıştır** düğmesine bas. Yeni S0, S1 ve S2 ortalamaları sırasıyla **7,76**, **5,42** ve **9,21 dakika** olur. Saatlik grafik ve uzun bekleme oranları aynı çalıştırmadan gelir.
3. 37 değerine dönüp yeniden çalıştır. Tohum **20261202**, tekrar sayısı **30**. Aynı girdilerle aynı sonuçlar gelir.

Hız alanı 1–200 öğrenci/saat aralığında 11.00–12.00 dilimini değiştirir. **Mevcut gişe** sayısı 2–8 arasında tam sayı olarak normal saatlere uygulanır. Öğlen tek gişe açık kalır. S1, değişiklik sonrası geliş hızı en yüksek olan saat dilimine ek gişe açar. S2, en az iki gişe açıkken birini belgeye ayırır.

Her iki deneyi komut satırından çalıştırmak için:

```sh
cargo run --release --locked -- config/demo.toml results/demo
cargo run --release --locked -- --demo 50 2 results/rate-50
open results/demo/report.html results/rate-50/report.html
```

## Testler

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
xcrun simctl list devices available
```

Listeden bir iPhone Simulator’ın kimliğini kullanarak iki XCTest grubunu birlikte çalıştır. Geçici derleme klasörü, Finder özniteliklerinin Simulator imzalama işlemini etkilemesini önler.

```sh
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \
  -destination 'platform=iOS Simulator,id=SIMULATOR_UDID' \
  -derivedDataPath "$(mktemp -d /tmp/queue-demo.XXXXXX)" \
  -parallel-testing-enabled NO test
```

Testler, 37 ve 50 öğrenci/saat için uygulamadaki ortalamaları, uzun bekleme oranlarını ve saatlik kuyruk değerlerini CLI CSV çıktılarından türetilen referansla karşılaştırır. Çıktıları güncelledikten sonra referansı yenilemek için:

```sh
python3 ios/QueueDemoTests/refresh-fixtures.py results/demo results/rate-50
```

[Doğrulama kaydı](docs/verification.md), uygulanan testleri ve sonuçlarını gösterir.
