# Öğrenci İşleri Kuyruğu Benzetimi

[![Lisans: MIT](https://img.shields.io/badge/Lisans-MIT-blue.svg)](LICENSE)
![Rust 2021](https://img.shields.io/badge/Rust-2021-b7410e.svg)
![iOS 17+](https://img.shields.io/badge/iOS-17%2B-lightgrey.svg)

Kayıt haftasında öğrenci işleri önünde oluşan kuyruğun **ayrık olay benzetimi**. Benzetim motoru Rust ile yazıldı. Aynı motor hem komut satırında rapor üretiyor hem de SwiftUI ile yazılmış bir iPhone uygulamasının içinde çalışıyor.

<p align="center">
  <img src="docs/media/app-demo.gif" width="300" alt="iPhone uygulamasında geliş hızı 50’ye çıkarılıyor, sonra tekrar sayısı 30 yapılıp benzetim yeniden çalıştırılıyor">
</p>
<p align="center"><a href="docs/media/app-demo.mp4">Videoyu MP4 olarak aç</a></p>

| Bölüm | Nerede | Ne var |
| --- | --- | --- |
| **Rust motoru** | [`src/`](src) · [anlatım](#rust-motoru) | Olay döngüsü, deney ve istatistik, C arayüzü |
| **Sonuçlar** | [`results/demo/`](results/demo) · [özet](#sonuçlar) | 1000 tekrarlı deneyin CSV tabloları, grafikleri ve HTML raporu |
| **iPhone uygulaması** | [`ios/`](ios) · [anlatım](#iphone-uygulaması-ve-rust-bağlantısı) | SwiftUI arayüzü, Rust köprüsü ve testler |

## İçindekiler

1. [Araştırma](#araştırma)
2. [Sonuçlar](#sonuçlar)
3. [Benzetim modeli](#benzetim-modeli)
4. [Rust motoru](#rust-motoru)
5. [iPhone uygulaması ve Rust bağlantısı](#iphone-uygulaması-ve-rust-bağlantısı)
6. [Kurulum ve çalıştırma](#kurulum-ve-çalıştırma)
7. [Testler ve doğrulama](#testler-ve-doğrulama)
8. [Kaynaklar](#kaynaklar)
9. [Lisans ve kaynak gösterme](#lisans-ve-kaynak-gösterme)

## Araştırma

Kayıt haftasında öğrenciler ders kaydı, onay, belge ve harç işleri için aynı ofise gelir. Gelişler gün içinde eşit dağılmaz ve öğleden önce yığılır. Öğle arasında ise açık gişe sayısı düşer. Çalışma üç soruya cevap arar:

| # | Soru | Senaryo |
| --- | --- | --- |
| 1 | Mevcut düzende öğrenciler ne kadar bekliyor, kuyruk hangi saatlerde uzuyor? | **S0** Mevcut düzen: takvimdeki gişeler, ortak kuyruk, ilk gelen ilk hizmet alır |
| 2 | En yoğun saatte bir gişe daha açmak ortalama beklemeyi 15 dakikanın altına indiriyor mu? | **S1** Ek gişe: en yüksek geliş hızlı dilimde ortak kuyruğa üçüncü bir gişe |
| 3 | Bir gişeyi belge işlemlerine ayırmak diğer işlemlerin beklemesini nasıl etkiliyor? | **S2** Belge gişesi: en az iki gişe açıkken biri yalnız belge işlerine bakar |

**Kapsam.** Kayıt haftasında bir iş günü, 09.00–17.00. Öğrenci ofise geldiği andan hizmeti bitene ya da sıradan ayrılana kadar izlenir. Telefon, e-posta ve çevrimiçi işlemler kapsam dışındadır.

**Ölçütler.** Bekleme süresi geliş ile hizmet başlangıcı arasındaki süredir. Ortalama beklemenin yanında P90, 15 dakikayı aşan beklemelerin oranı, kuyruktan ayrılma oranı, gişe kullanımı ve zaman ağırlıklı kuyruk uzunluğu ölçülür.

### Girdiler

Örnek girdiler **sentetiktir**. Parametreler [`config/demo.toml`](config/demo.toml) dosyasındadır. Gözlem verisi toplandığında aynı dosyanın bir kopyası güncellenerek model yeniden çalıştırılabilir (bkz. [gözlem kılavuzu](docs/observations.md)).

| Saat | 09 | 10 | **11** | 12 | 13 | 14 | 15 | 16 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Öğrenci/saat | 14 | 22 | **37** | 7 | 23 | 16 | 11 | 8 |
| Açık gişe | 2 | 2 | 2 | 1 | 2 | 2 | 2 | 2 |

| Rassal değişken | Dağılım | Parametre |
| --- | --- | --- |
| Gelişler arası süre | Saat dilimine göre hızı değişen Poisson süreci (dilim içinde üstel) | Yukarıdaki saatlik hızlar |
| İşlem türü | Kategorik | Belge %40, kayıt %36, harç %10, diğer %14 |
| Hizmet süresi | Lognormal, işlem türüne göre | Ortalama 3,5 / 7,0 / 5,0 / 6,0 dk |
| Sabır süresi | Üstel | Ortalama 45 dk |

### Deney tasarımı

- **Sonlanan benzetim.** Her tekrar 09.00’da boş kuyrukla başlayan bir gündür. 17.00’den sonra yeni geliş alınmaz, sıradakilere hizmet devam eder. Isınma dönemi gerekmez.
- **1000 bağımsız tekrar.** Sabit ana tohum `20261202`. Tekrar sayısı uygulamadan ve komut satırından değiştirilebilir (bkz. [tekrar sayısı](#tekrar-sayısı)).
- **Ortak rassal sayılar.** Aynı 1000 gün üç senaryoya da aynen verilir. Senaryolar arasındaki fark yalnızca gişe düzeninden gelir ve eşleştirilmiş farkın güven aralığı daralır.
- **%95 t güven aralıkları.** Günlük ortalamalardan ve gün gün eşleştirilmiş farklardan hesaplanır.

## Sonuçlar

| Ölçüt | S0 Mevcut düzen | S1 Ek gişe | S2 Belge gişesi |
| --- | --- | --- | --- |
| Ortalama bekleme (dk) | **5,63** | **3,50** | **8,07** |
| %95 güven aralığı (dk) | [5,51 – 5,74] | [3,41 – 3,59] | [7,94 – 8,19] |
| P90 bekleme (dk) | 15,99 | 9,96 | 24,65 |
| 15 dakikayı aşan bekleme | %11,26 | %3,40 | %20,77 |
| Kuyruktan ayrılma | %13,54 | %8,26 | %19,36 |
| Gişe kullanımı | %69,39 | %68,80 | %62,49 |
| Ortalama kuyruk (öğrenci) | 1,75 | 1,06 | 2,51 |

S1’in S0’a göre eşleştirilmiş farkı **−2,12 dakika** (%95 GA −2,18 ile −2,07). Aralık sıfırı içermediği için fark anlamlıdır.

<p align="center"><img src="docs/media/queue_by_time.svg" width="760" alt="Üç senaryoda saat dilimine göre ortalama kuyruk uzunluğu"></p>

Kuyruk 11.00–12.00 diliminde zirve yapar: S0’da ortalama 5,88, S1’de 2,70 öğrenci. Öğle arasında tek gişe açık olduğu için kuyruk yavaş erir. S1’de yoğun saatten devreden kuyruk küçük olduğu için öğle arasında da kuyruk daha kısadır.

<p align="center"><img src="docs/media/wait_by_request.svg" width="760" alt="Belge işlemleri ve diğer işlemler için ortalama bekleme"></p>

Belge gişesi belge işlemlerinin beklemesini 5,61’den 2,55 dakikaya indirir. Ama diğer işlemlerin beklemesi 5,66’dan 12,84 dakikaya çıkar. Belge gişesi, sırada yalnız kayıt ve harç öğrencileri varken boş kalabilir.

**Ham çıktılar:** [senaryo özeti](results/demo/scenario_summary.csv) · [tekrar bazında sonuçlar](results/demo/replication_metrics.csv) · [saatlik kuyruk](results/demo/hourly_queue.csv) · [sabır duyarlılığı](results/demo/patience_sensitivity.csv) · [kullanılan parametreler](results/demo/run_config.toml)

### Sorulara cevap

1. Mevcut düzende ortalama bekleme 5,63 dakikadır. Kuyruk 11.00–12.00’de en uzundur ve tek gişeli öğle arasında yavaş erir.
2. Ortalama zaten 15 dakikanın altındadır. Ek gişe onu 3,50 dakikaya indirir. Asıl katkısı uzun beklemeleri (%11,3 → %3,4) ve ayrılmaları (%13,5 → %8,3) azaltmasıdır.
3. Belge gişesi belge işlerini hızlandırır ama diğer işlemlerin beklemesini iki katından fazla artırır. Genel ortalama 8,07 dakikaya çıkar.

### Tekrar sayısı

Tekrar sayısı arttıkça ortalamanın güven aralığı yaklaşık `1/√n` hızıyla daralır. S0 için:

| Tekrar | Ortalama bekleme (dk) | %95 güven aralığı (dk) | Yarı genişlik (dk) |
| --- | --- | --- | --- |
| 30 | 5,86 | [5,10 – 6,61] | ±0,76 |
| **1000** | **5,63** | **[5,51 – 5,74]** | **±0,12** |
| 10.000 | 5,62 | [5,58 – 5,66] | ±0,04 |

30 tekrarda da senaryoların sıralaması aynıdır, ancak ortalamadaki belirsizlik yaklaşık altı kat fazladır. 1000 tekrardan 10.000 tekrara çıkmak S0 ortalamasını yalnızca 0,01 dakika değiştirir. Bu yüzden ana deneyde 1000 tekrar kullanılır.

### Duyarlılık

| Ortalama sabır | S0 bekleme | S1 bekleme | S2 bekleme | S0 ayrılma | S1 ayrılma |
| --- | --- | --- | --- | --- | --- |
| 30 dk | 4,27 | 2,82 | 5,90 | %15,44 | %9,95 |
| 45 dk | 5,63 | 3,50 | 8,07 | %13,54 | %8,26 |
| 67,5 dk | 7,38 | 4,29 | 10,93 | %11,67 | %6,69 |

Sabır varsayımı değiştiğinde senaryoların sıralaması değişmez. Yoğun saatte geliş hızı 50 öğrenci/saate çıkarıldığında ortalama bekleme S0’da 8,00, S1’de 5,55, S2’de 9,86 dakikadır.

**Sınırlılık.** Girdiler sentetiktir ve model saha gözlemleriyle kalibre edilmemiştir. Ortalama bekleme yalnızca hizmet alan öğrencileri kapsar, sıradan ayrılanlar bu ortalamaya girmez. Üstel sabır varsayımı kısa sürede ayrılma olasılığını yüksek tutar. Bir personel kararından önce gelişler, işlem süreleri ve ayrılmalar ölçülmeli, model ayrı bir gözlem günüyle sınanmalıdır.

## Benzetim modeli

| Kavram | Bu sistemde |
| --- | --- |
| Varlık | Öğrenci ziyareti |
| Nitelikler | Geliş zamanı, işlem türü, hizmet süresi, sabır süresi |
| Kaynak | Gişeler (normalde 2, öğlen 1, S1’de yoğun saatte +1) |
| Kuyruk | Ortak FIFO sıra (S2’de belge ve diğer işlemler ayrı) |
| Durum değişkenleri | Kuyruktaki öğrenciler, gişelerin dolu/boş durumu, açık gişe sayısı, benzetim saati |
| Olaylar | Geliş, hizmet bitişi, sabır sonu, gişe değişimi |

Saat sürekli ilerlemez, bir sonraki olayın zamanına atlar. Aynı anda birden fazla olay olursa sıra sabittir: gişe değişimi → hizmet bitişi → sabır sonu → geliş → boş gişelere öğrenci alma.

```mermaid
flowchart LR
    A["Geliş"] --> B{"Uygun gişe boş mu?"}
    B -- Evet --> D["Hizmet"]
    B -- Hayır --> C["Kuyruk"]
    C -- "Gişe boşaldı" --> D
    C -- "Sabır doldu" --> E["Hizmet almadan ayrılır"]
    D --> F["Çıkış"]
```

**Elle doğrulama örneği.** Tek gişe, öğrenciler 0, 2 ve 4. dakikada geliyor, hizmet süreleri 5, 3 ve 2 dakika.

| Saat | Olay | Kuyruk | Gişe | Olay listesi |
| --- | --- | --- | --- | --- |
| 0 | A gelir, hemen başlar | 0 | A | B geliş 2 · A bitiş 5 |
| 2 | B gelir, sıraya girer | 1 | A | C geliş 4 · A bitiş 5 |
| 4 | C gelir, sıraya girer | 2 | A | A bitiş 5 |
| 5 | A biter, B başlar (bekleme 3) | 1 | B | B bitiş 8 |
| 8 | B biter, C başlar (bekleme 4) | 0 | C | C bitiş 10 |
| 10 | C biter | 0 | Boş | — |

Beklemeler 0, 3 ve 4 dakika, kuyruk alanı 1·2 + 2·1 + 1·3 = 7 öğrenci-dakika. Rust testi `reproduces_hand_worked_fifo_example` aynı örneği çalıştırıp bu değerleri kontrol eder.

## Rust motoru

```mermaid
flowchart LR
    T["config/demo.toml"] --> C["config.rs<br/>rassal günü üretir"]
    C --> M["model.rs<br/>olay döngüsü"]
    M --> X["experiment.rs<br/>1000 tekrar × 3 senaryo, istatistik"]
    X --> R["main.rs + report.rs<br/>CSV, SVG, HTML"]
    X --> F["ffi.rs<br/>C arayüzü"]
    F --> I["iPhone uygulaması"]
```

| Dosya | Görevi |
| --- | --- |
| [`src/config.rs`](src/config.rs) | Girdileri okur, doğrular ve bir günün öğrencilerini üretir |
| [`src/model.rs`](src/model.rs) | Olay döngüsü, senaryo kuralları ve ölçüm sayaçları |
| [`src/experiment.rs`](src/experiment.rs) | Tekrarlar, güven aralıkları, P90, duyarlılık analizi ve CSV çıktıları |
| [`src/report.rs`](src/report.rs) | HTML sonuç sayfası ve SVG grafikler |
| [`src/demo.rs`](src/demo.rs) | Uygulamanın değiştirdiği üç girdi (yoğun saat hızı, gişe sayısı, tekrar sayısı) |
| [`src/ffi.rs`](src/ffi.rs) | Swift’in çağırdığı C arayüzü |
| [`src/main.rs`](src/main.rs) | Komut satırı programı |

### Bir günün üretilmesi

Gelişler her saat dilimi içinde üstel aralıklarla üretilir. Böylece hızı saat dilimine göre değişen bir Poisson süreci elde edilir ([`config.rs`](src/config.rs)):

```rust
let mut arrival = start + exponential(&mut rng) * (60.0 / slot.arrivals_per_hour);
while arrival < end {
    students.push(self.sample_student(arrival, &mut rng, &weights));
    arrival += exponential(&mut rng) * (60.0 / slot.arrivals_per_hour);
}
```

Üstel sayılar ters dönüşümle (`-ln U`), lognormal hizmet süreleri Box–Muller ile üretilen standart normal değişkenden `exp(μ + σZ)` olarak elde edilir. `μ = ln(ortalama) − σ²/2` alındığı için dağılımın ortalaması istenen değere eşittir. Rassal sayı üreteci tohumlanmış `ChaCha8Rng` olduğundan aynı tohum her bilgisayarda aynı günü üretir.

### Olay döngüsü

`Simulation` yapısı modelin durum değişkenlerini tutar ([`model.rs`](src/model.rs)):

```rust
struct Simulation<'a> {
    waiting: Vec<usize>,            // kuyruktaki öğrenciler, geliş sırasıyla
    counter_ends: Vec<Option<f64>>, // her gişe: None boş, Some(t) t anında bitecek
    next_arrival: usize,            // sıradaki gelecek öğrenci
    slot: usize,                    // içinde bulunulan saat dilimi
    boundary: f64,                  // dilimin bittiği an
    clock: f64,                     // benzetim saati
    day: Day,                       // sayaçlar, kuyruk alanı, beklemeler
    // ...
}
```

`advance()` her çağrıda tek bir olay işler:

```rust
let time = next_arrival_time        // sıradaki geliş
    .min(next_completion)           // en erken biten gişe
    .min(next_abandonment)          // kuyrukta sabrı en erken dolan
    .min(self.boundary);            // saat dilimi sınırı
if !time.is_finite() {
    return false;                   // olay kalmadı, gün bitti
}
self.integrate(time - self.clock);  // kuyruk alanı ve meşgul gişe süresi
self.clock = time;
// sırayla: gişe değişimi, hizmet bitişleri, sabır sonları, gelişler
self.dispatch();                    // boş gişeler sıradakini alır
```

Senaryolar aynı döngüyü kullanır. Fark, boş bir gişenin kuyruktan kimi alabileceğindedir:

```rust
let position = self.waiting.iter().position(|&index| {
    let is_document = self.students[index].category == Category::Document;
    document_only.is_none_or(|dedicated| dedicated == is_document)
});
```

`document_only` S0 ve S1’de `None` olur ve kuyruktaki ilk öğrenci alınır. S2’de belge gişesi için `Some(true)`, diğer gişe için `Some(false)` olur.

### Deney

```rust
let days = sample_days(config);              // 1000 gün bir kez üretilir
let baseline = run_scenarios(config, &days); // aynı günler S0, S1 ve S2’ye verilir
```

Güven aralığı günlük ortalamalardan `x̄ ± t(0,975; n−1) · s/√n` ile hesaplanır. Senaryo farkı için aynı formül gün gün farklara uygulanır. Aynı girdilerle 10.000 gün çalıştırıldığında S0 ortalaması 5,62 dakika çıkar. Bu değer 1000 tekrarlı deneyin güven aralığının içindedir.

### Neden Rust?

- **Açık olay mantığı.** Benzetim saati, olay seçimi ve durum güncellemesi bir kütüphanenin içinde değil, doğrudan kodda görünür.
- **Tekrarlanabilirlik.** Sabit tohum ve sürümü sabitlenmiş bağımlılıklarla aynı girdi her bilgisayarda aynı sonucu verir.
- **Hız.** 10.000 gün × 3 senaryo × 3 sabır varsayımı, yani 90.000 benzetim günü, Apple Silicon bir Mac’te yaklaşık 1,3 saniye sürer. 1000 tekrarlı ana deney, dosyaların yazılmasıyla birlikte yaklaşık 0,1 saniyedir.
- **Tek motor.** Aynı kod hem komut satırında hem iPhone uygulamasında çalışır.

Bu projenin ölçeğinde Python da yeterli olurdu. Hız farkı çok sayıda tekrar, birden fazla birim veya geniş senaryo taraması gerektiğinde belirleyici olur.

## iPhone uygulaması ve Rust bağlantısı

<p align="center">
  <img src="docs/media/app-37.png" width="260" alt="Varsayılan deney: saatte 37 öğrenci">
  &nbsp;&nbsp;
  <img src="docs/media/app-50.png" width="260" alt="Yoğun saatte 50 öğrenci">
</p>

Uygulama Swift ile yazıldı: arayüz SwiftUI, grafik Swift Charts. Benzetim hesabının tamamı Rust motorunda yapılır. Swift ile Rust arasında ortak dil olarak C kullanılır.

```mermaid
sequenceDiagram
    participant V as SimulationView (SwiftUI)
    participant M as SimulationModel
    participant E as QueueEngine.swift
    participant R as ffi.rs (Rust)
    participant X as experiment.rs
    V->>M: Benzetimi çalıştır
    M->>M: Girdiyi doğrula, arka plan görevine geç
    M->>E: run(input)
    E->>R: queue_demo_run(rate, counters, replications, &raw)
    R->>X: demo::config + evaluate (varsayılan 1000 tekrar × 3 senaryo)
    X-->>R: Özet sonuçlar
    R-->>E: QueueResults doldurulur, durum kodu 0
    E-->>M: SimulationResult (Swift yapıları)
    M-->>V: Tablo ve grafik güncellenir
```

Köprü dört parçadan oluşur.

**1. Rust C arayüzü açar** ([`src/ffi.rs`](src/ffi.rs)). `#[repr(C)]` yapıların bellekte C ile aynı düzende durmasını, `#[no_mangle] extern "C"` fonksiyon adının derlemede değişmemesini sağlar.

```rust
#[repr(C)]
pub struct QueueScenario {
    pub mean_wait_minutes: f64,
    pub over_target_pct: f64,
    pub slot_queues: [f64; 8],
}

#[no_mangle]
pub unsafe extern "C" fn queue_demo_run(
    rate: f64,
    counters: u32,
    replications: u32,
    out: *mut QueueResults,
) -> i32 {
    write_result(out, || run(rate, counters, replications))
}
```

Diziler sabit boyutludur (3 senaryo, 8 saat dilimi). Swift boş bir yapı verir, Rust onu doldurur. Diller arasında bellek ayırma ve serbest bırakma gerekmez. Rust tarafında oluşabilecek bir panik `catch_unwind` ile yakalanır ve uygulamaya durum kodu olarak döner: `0` başarılı, `1` geçersiz hız, `2` geçersiz gişe sayısı, `3` motor hatası, `4` geçersiz tekrar sayısı.

**2. C başlık dosyası** ([`ios/Rust/QueueBridge.h`](ios/Rust/QueueBridge.h)). Aynı yapılar ve fonksiyon imzaları C’de tanımlanır. Xcode bu dosyayı bridging header olarak kullanır ve Swift fonksiyonları buradan tanır.

```c
typedef struct {
    double mean_wait_minutes;
    double over_target_pct;
    double slot_queues[QUEUE_SLOT_COUNT];
} QueueScenario;

int32_t queue_demo_run(double rate, uint32_t counters, uint32_t replications, QueueResults *out);
```

**3. Derleme** ([`ios/Rust/build-library.sh`](ios/Rust/build-library.sh)). Xcode her derlemede önce bu betiği çalıştırır. Betik Rust kodunu seçilen iOS hedefi için statik kütüphane olarak derler ve uygulamaya bağlar. Uygulama bu yüzden internet olmadan çalışır.

```sh
cargo build --lib --release --locked --target aarch64-apple-ios-sim
# çıktı: libstudent_services_queue_simulation.a
```

[`Cargo.toml`](Cargo.toml) içindeki `crate-type = ["rlib", "staticlib"]` satırı aynı kodun hem komut satırı programına hem de bu statik kütüphaneye derlenmesini sağlar.

**4. Swift çağrısı** ([`ios/QueueDemo/QueueEngine.swift`](ios/QueueDemo/QueueEngine.swift)):

```swift
var raw = QueueResults()
try SimulationError.check(
    queue_demo_run(input.arrivalRate, input.regularCounters, input.replications, &raw)
)
// raw içindeki C dizileri Swift dizilerine çevrilir
```

[`SimulationModel.swift`](ios/QueueDemo/SimulationModel.swift) girdiyi doğrular (1–200 öğrenci/saat, 2–8 gişe, 2–10000 tekrar, virgüllü yazım), hesabı `Task.detached` ile arka planda çalıştırır ve sonuç gelince `@Observable` sayesinde ekranı günceller. Arayüz [`QueueDemoApp.swift`](ios/QueueDemo/QueueDemoApp.swift) içindedir.

### Uygulamayı çalıştırma

**Hızlı başlatma.** Mac’te Xcode, bir iOS Simulator ve Rust kuruluysa proje kökündeki [`run-ios-demo.command`](run-ios-demo.command) dosyasına Finder’da çift tıkla ya da terminalden `./run-ios-demo.command` çalıştır. Başlatıcı uygun Simulator’ı seçer, gerekirse Rust hedefini kurar, uygulamayı derler ve açar.

**Xcode ile.** Uygulama iOS 17 ve üzerinde çalışır.

```sh
rustup target add aarch64-apple-ios-sim   # Apple Silicon Simulator
# rustup target add x86_64-apple-ios     # Intel Simulator
# rustup target add aarch64-apple-ios    # Fiziksel iPhone
open ios/QueueDemo.xcodeproj
```

Xcode’da **QueueDemo** şemasını ve bir iPhone Simulator seçip **Run** ile aç. Fiziksel iPhone için **Signing & Capabilities** bölümünde kendi geliştirme takımını seç.

**Kullanım.** Açılışta sonuçlar 11.00–12.00 dilimi için saatte 37 öğrenci, 2 gişe ve 1000 tekrarla hesaplanır. **Öğrenci/saat** alanını 50 yapıp **Benzetimi çalıştır** düğmesine basınca ortalamalar S0 8,00, S1 5,55 ve S2 9,86 dakika olur. 37’ye dönüldüğünde aynı tohum sayesinde ilk sonuçlar aynen geri gelir. **Tekrar sayısı** 30 yapıldığında ortalamalar S0 5,86, S1 3,59 ve S2 7,94 dakika olur.

## Kurulum ve çalıştırma

Rust ve Cargo kurulu olmalıdır. Komutları proje klasöründe çalıştır.

```sh
cargo test --locked
cargo run --release --locked
open results/demo/report.html
```

Program varsayılan olarak `config/demo.toml` dosyasını okur ve sonuçları `results/demo/` klasörüne yazar. Başka bir girdi dosyası ve çıktı klasörü verilebilir, yoğun saat hızı, gişe sayısı ve tekrar sayısı da doğrudan değiştirilebilir:

```sh
cargo run --release --locked -- config/demo.toml results/check
cargo run --release --locked -- --demo 50 2 results/rate-50
cargo run --release --locked -- --replications 30 config/demo.toml results/rep-30
```

| Çıktı | İçerik |
| --- | --- |
| `report.html` | Senaryo tablosu, 15 dakika hedefi, saatlik kuyruk ve işlem türü grafikleri |
| `scenario_summary.csv` | Güven aralıkları, P90, uzun bekleme ve ayrılma oranları, gişe kullanımı |
| `replication_metrics.csv` | Her tekrar için ayrı sonuçlar |
| `hourly_queue.csv` | Saat dilimine göre zaman ağırlıklı kuyruk uzunluğu |
| `patience_sensitivity.csv` | Sabır varsayımı değiştiğinde bekleme ve ayrılma |
| `queue_by_time.svg`, `wait_by_request.svg` | Grafikler |
| `run_config.toml` | Çalıştırmada kullanılan parametreler |

Varsayılan deneyin çıktıları [`results/demo/`](results/demo) içinde depoda tutulur. Diğer çıktı klasörleri depoya eklenmez.

**Gözlem verisiyle kullanma.** [Ziyaret şablonu](data/observation_template.csv) ve [gişe şablonu](data/staffing_template.csv) ile gözlem kaydedilir. Gözlemlerden hesaplanan saatlik geliş hızları, işlem türü oranları, hizmet süreleri ve gişe takvimi `config/demo.toml` dosyasının bir kopyasına yazılır. Ayrıntılar [gözlem kılavuzunda](docs/observations.md) ve [model tanımında](docs/model.md).

## Testler ve doğrulama

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Rust tarafında 10 test vardır: elle çözülen FIFO örneği, ek gişenin vardiya sonu, belge yönlendirmesi, sabır ve kapanış kuralları, güven aralığı formülü, aynı tohumla aynı sonuç, tekrar sayısının uygulanması ve C arayüzünün geçersiz girdiye tepkisi.

iOS tarafında birim testleri uygulamadaki ortalamaları, uzun bekleme oranlarını ve saatlik kuyruk değerlerini komut satırı CSV çıktılarıyla 0,000001 hassasiyetle karşılaştırır. Arayüz testi hızı 50’ye çıkarıp, sonra tekrar sayısını 30’a indirip ekrandaki değerlerin güncellendiğini kontrol eder.

```sh
xcrun simctl list devices available
xcodebuild -project ios/QueueDemo.xcodeproj -scheme QueueDemo \
  -destination 'platform=iOS Simulator,id=SIMULATOR_UDID' \
  -derivedDataPath "$(mktemp -d /tmp/queue-demo.XXXXXX)" \
  -parallel-testing-enabled NO test
```

Komut satırı çıktıları değiştiğinde iOS test referansını yenilemek için:

```sh
python3 ios/QueueDemoTests/refresh-fixtures.py results/demo results/rate-50 results/rep-30
```

Son çalıştırmaların kaydı [doğrulama kaydında](docs/verification.md).

## Kaynaklar

- Banks, J., Carson, J. S., Nelson, B. L. ve Nicol, D. M. (2010). *Discrete-Event System Simulation*. 5. baskı. Pearson.
- Law, A. M. (2015). *Simulation Modeling and Analysis*. 5. baskı. McGraw-Hill Education.

## Lisans ve kaynak gösterme

Bu proje [MIT lisansı](LICENSE) ile yayımlanır. Kod, telif ve lisans metni korunarak kullanılabilir, değiştirilebilir ve dağıtılabilir.

Akademik çalışmalarda kaynak göstermek için [`CITATION.cff`](CITATION.cff) dosyasındaki bilgiler kullanılabilir. GitHub bu dosyadan hazır alıntı metni üretir (**Cite this repository**).

Doğrudan kullanılan Rust kütüphaneleri `rand`, `rand_chacha`, `serde` ve `toml` kendi lisanslarına (MIT veya Apache-2.0) tabidir.
