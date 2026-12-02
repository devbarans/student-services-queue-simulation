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

Örnek deneyde S0’da günlük ortalama bekleme 5,86 dakika, S1’de 3,59 dakikadır. Girdiler sentetiktir.
