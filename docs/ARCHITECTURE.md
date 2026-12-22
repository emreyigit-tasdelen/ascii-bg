# ARCHITECTURE

Windows için gerçek zamanlı, prosedürel ASCII canlı duvar kağıdı. Rust + wgpu (DX12, yedek Vulkan) + windows-rs.
Görsel kurallar: `docs/STYLE.md`. Sahne spec'leri: `docs/scenes/*.md`. Bütçe: `docs/PERF.md`.

## 1. Modül tablosu (dosya → sorumluluk → bağımlılık)

Her dosya tek sorumluluklu, ~300 satırın altında.

| Dosya | Sorumluluk | Bağımlı olduğu |
|---|---|---|
| `src/main.rs` | Giriş, CLI bayrakları (`--seed`, `--bench N`, `--fake-monitors`), mutex, olay döngüsü | tümü |
| `src/config.rs` | `config.toml` oku/yaz (serde+toml), varsayılanlar, doğrulama | — |
| `src/rng.rs` | OS entropisi / `--seed`, bölünebilir RNG akışları (varlık başına) | — |
| `src/noise.rs` | Perlin/Simplex/curl (CPU), WGSL karşılığı `shaders/noise.wgsl` | rng |
| `src/win/mod.rs` | Win32 ortak yardımcılar (W API, UTF-16, hata) | — |
| `src/win/desktop.rs` | Progman/WorkerW bulma, pencereyi gömme (eski + 24H2+ hiyerarşi), temizlik | win/mod |
| `src/win/monitors.rs` | Monitör numaralandırma, DPI, yerleşim, `WM_DISPLAYCHANGE` | win/mod |
| `src/win/placement.rs` | Monitör/Explorer değişiminde pencere uzlaştırma, konum doğrulama, yeniden deneme (D31) | win/desktop, win/monitors, win/window |
| `src/win/power.rs` | Tam ekran/maksimize algısı, kilit ekranı, ekran kapalı, pil tasarrufu | win/mod |
| `src/win/tray.rs` | Tray ikonu + menü (sahne seç, HUD, çıkış, otomatik başlangıç) | config |
| `src/win/autostart.rs` | HKCU Run kaydı | win/mod |
| `src/world.rs` | Sanal masaüstü dünyası: monitör dikdörtgenleri birleşimi, geçiş/çarpışma sorguları | win/monitors |
| `src/sim/mod.rs` | Sabit adımlı sim döngüsü (30 Hz), sahne arayüzü (trait `Scene`) | world, rng |
| `src/sim/{aquarium,stars,lanterns,blackhole}.rs` | Sahne başına CPU sim (ajanlar, SoA); karadelik yalnız parametre | sim/mod, noise |
| `src/render/mod.rs` | Soyut renderer arayüzü (D3D11'e taşınabilir tek sınır) | — |
| `src/render/device.rs` | wgpu instance/adapter/device seçimi (`gpu = auto/integrated/discrete`) | config |
| `src/render/surface.rs` | Pencere başına swapchain, yeniden boyutlandırma | device |
| `src/render/atlas.rs` | Gömülü OFL fonttan glyph atlas (fontdue), açılışta | device |
| `src/render/scene_pass.rs` | Geçiş 1: hücre çözünürlüğünde offscreen (parlaklık+renk+kenar yönü) | device |
| `src/render/ascii_pass.rs` | Geçiş 2: tam çözünürlükte glyph seçimi + atlas örnekleme | atlas |
| `src/render/post.rs` | Frame blend + bloom (config ile açılır/kapanır) | device |
| `src/render/hud.rs` | İsteğe bağlı köşe HUD metni | atlas |
| `src/quality.rs` | Uyarlanır kalite kademeleri (histerezis), kare süresi ölçümü | config |
| `src/bench.rs` | `--bench N` ölçümü: ort/p99 kare süresi, CPU, RAM | quality |
| `shaders/*.wgsl` | `noise`, `scene_*`, `ascii`, `post`, `blackhole`, `stars` | — |
| `assets/font/` | Gömülü OFL monospace font + lisans | — |

## 2. Veri akışı (kare başına)

```
OS olayları ──► olay döngüsü (bekler; duraklatılmışken polling yok)
sim (30 Hz sabit adım, dünya koordinatı, SoA)
  └─► tek küçük tampon yüklemesi (ajanlar + sahne uniform) ──► GPU
Her ETKİN monitör penceresi için:
  Geçiş 1: scene_pass   → hücre ızgarası dokusu (parlaklık, renk, kenar yönü)
  Geçiş 2: ascii_pass   → parlaklık rampası→glyph, atlas örnekle, renkle çarp
  (isteğe bağlı) post   → önceki kare izi + bloom
  present (vsync, kare gecikmesi 1)
```

- Çizim, sim hızından bağımsız; sim ilerlemesi `dt` birikimiyle, görsel interpolasyon yok (30 Hz yeterli, shader gürültüyle yumuşatır).
- CPU'da hücre döngüsü YOK. Glyph seçimi, renk, gürültü, yıldız, karadelik shader'da.
- Karede sıfır heap tahsisi: tamponlar açılışta ayrılır, yeniden kullanılır.
- "Kaynayan doku": glyph seçiminde sınıf içi indeks = hash(hücre, zaman bölmesi); kenar hücrelerinde zaman terimi 0.

## 3. Çoklu ekran modeli

- Dünya = sanal masaüstü, FİZİKSEL piksel koordinatları, monitör dikdörtgenlerinin birleşimi.
- Monitör kimliği: konum + `MONITORINFOF_PRIMARY`. `\\.\DISPLAYn` numarası ASLA sıra/birincillik için kullanılmaz.
- Monitör başına: dikdörtgen, DPI ölçeği, yenileme hızı, yönlendirme. Hücre boyutu = taban hücre × DPI ölçeği (hücre ızgarası monitör başına yerel).
- Varlık dünya koordinatında yaşar; bir monitör yalnız kendi dikdörtgenine düşen kısmı çizer (görüş alanı = dikdörtgen). Bitişik kenardan kesintisiz geçer.
- Sınır: dünya dışına (boşluk/bitişik olmayan bölge) çıkacak yön için `world.rs` "en yakın iç nokta + yüzey normali" döndürür; yönlendirme bunu kaçınma kuvvetine çevirir.
- `WM_DISPLAYCHANGE`: monitör listesi yeniden kurulur, pencereler/swapchain'ler eşlenir (aynı monitör korunur, yeni olan eklenir, giden kapanır), sim durumu KORUNUR; dünyadan düşen varlıklar en yakın iç noktaya çekilir.
- `--fake-monitors "<WxH+X+Y[@scale]>,..."`: pencereli modda tek pencereyi sahte monitör bölgelerine böler; `world.rs` ve renderer aynı kod yolunu kullanır. Üçlü, dikey kaydırmalı, aralıklı, farklı boyut/DPI senaryoları bununla test edilir.
- Karadelik tek monitörde: `placement = primary | center` (center = dünya merkezine en yakın monitör); diğerleri `others = stars | off`.

## 4. Windows entegrasyonu

- Süreç PerMonitorV2 DPI farkındalıklı (manifest + çalışma zamanı doğrulaması).
- Gömme: `Progman`'a `0x052C` mesajı gönder; hiyerarşiyi tara. İki kip:
  - Eski: `SHELLDLL_DefView` penceresi bir `WorkerW` altında; ARKASINDAKİ kardeş `WorkerW`'nin çocuğu olarak pencere.
  - 24H2+: `SHELLDLL_DefView` `Progman` altında kalır; pencere `Progman`'ın çocuğu olarak SHELLDLL_DefView'in ARKASINA (z-sırası) konur.
  - Kip, çalışma anında hiyerarşiye bakılarak seçilir (sürüm numarasına değil). Bulunamazsa açık hata + temiz çıkış. Ayrıntı ve doğrulama F0'da; sonuç DECISIONS.md'ye işlenir.
- Pencere: `WS_CHILD`, tıklamaya şeffaf (`WS_EX_TRANSPARENT|NOACTIVATE|TOOLWINDOW`), monitör dikdörtgenine tam oturur.
- Tüm yollar Unicode güvenli (yalnız W API'leri); sayı/metin işleme yerel ayardan bağımsız (`f32` ayrıştırma `.` ile, büyük/küçük harf dönüşümü ASCII).
- Config: `%APPDATA%\ascii-bg\config.toml` (yoksa varsayılanla oluşturulur). Log: `%LOCALAPPDATA%\ascii-bg\`.
- Tek örnek: adlandırılmış mutex; ikinci örnek mevcut olana "tray'e git" sinyali gönderip çıkar.
- Otomatik başlangıç: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (yalnız kullanıcı isterse).
- Temiz çıkış/çökme: normal çıkışta pencereler yok edilir ve `SystemParametersInfo(SPI_SETDESKWALLPAPER)` ile orijinal duvar kağıdı yeniden çizdirilir; `panic="abort"` yüzünden ek olarak ayrı hafif bekçi (watchdog) yok, çökmede Windows pencereyi kapatır, F0 doğrulaması ile masaüstünün siyah kalmadığı ölçülür.

## 5. Duraklatma kuralları

| Durum | Davranış |
|---|---|
| Monitörde tam ekran/maksimize uygulama | O monitörün çizimi durur |
| Tüm monitörler durmuş | Sim de durur |
| Kilit ekranı / oturum kilitli / ekran kapalı | Hepsi duraklar |
| Pil tasarrufu | fps üst sınırı düşer (örn. 15) |
| Pilde (opsiyonel config) | Kademe bir düşer |
| Duraklatılmış | Olay beklenir, polling yok (~%0 CPU) |

Devam: olay (pencere değişimi, oturum açılması, güç) tetikler; zamanlayıcı yoklaması yok. Tam ekran algısı: önplan pencere + `SHQueryUserNotificationState` ve monitör kaplama kontrolü.

## 6. GPU / kalite

- Adapter tercihi `LowPower`; `gpu = auto | integrated | discrete`. Uygulama ayrık GPU'yu kendiliğinden uyandırmaz (`NvOptimusEnablement` benzeri dışa aktarımlar YOK).
- Uygun adapter yoksa açık hata mesajı + temiz çıkış.
- Kademeler Ultra/Yüksek/Orta/Düşük; her biri: hücre boyutu, bloom, frame blend, varlık sayısı, sim Hz. Hedef GPU ≤ 2 ms/monitör. Aşım N ardışık kare → bir kademe düşer; uzun süre rahat (≥ 60 sn) → bir kademe yükselir (histerezis). `quality = auto | ultra | high | medium | low`.
- Birden çok adaptörün sürdüğü monitörler: adaptörler arası kopya maliyeti F0/F1'de ölçülür, gerekirse monitör başına ayrı cihaz (DECISIONS.md).

## 7. Sahne arayüzü

`trait Scene { fn new(seed, &World, &Config) ; fn step(&mut self, dt); fn upload(&self, &mut GpuBuf); fn pass_desc(&self) -> ScenePassDesc }`
Sahne CPU'da yalnız ajan durumunu üretir; çizim `ScenePassDesc` ile seçilen WGSL pipeline'ında yapılır. Karadelik/yıldız: ajan tamponu boş/küçük, her şey shader.

## 8. Test/doğrulama ilkeleri

- Birim test: `world.rs` (birleşim, geçiş, sınır), `config.rs`, `rng.rs`, `quality.rs` (histerezis).
- Görsel doğrulama modelce yapılamaz → her görev sonunda kullanıcıya 1–3 maddelik kontrol listesi.
- `--bench` her özelliğin maliyetini PERF.md'ye yazar; bütçeyi aşan özellik varsayılan kapalı olur.
