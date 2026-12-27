# ROADMAP

Format: görev başına Dosyalar | Bağımlılık | Model | Kabul. Görev ≤ ~200 satır, tek oturum. Faz sonunda tag ve (onaylı) push.
Görsel doğrulama kullanıcıdadır; model "görsel kontrol" maddesini listeler.

## F0 Spike — WorkerW/Progman gömme (bu bitmeden başka faza GEÇME)
- [x] T0.1 Win32 yardımcıları, DPI farkındalığı, monitör numaralandırma + log
  Dosyalar: src/win/mod.rs, src/win/monitors.rs, build.rs/manifest | Bağımlılık: — | Model: Sonnet
  Kabul: derleniyor; her monitörün konum/boyut/DPI/PRIMARY değeri loglanıyor (DISPLAYn'den sıra çıkarılmıyor); görsel kontrol: log gerçek yerleşimle uyuşuyor.
- [x] T0.2 Progman/WorkerW hiyerarşi tespiti (eski + 24H2+) ve tek pencere gömme
  Dosyalar: src/win/desktop.rs | Bağımlılık: T0.1 | Model: Opus
  Kabul: build 26300'de pencere ikonların arkasında görünür; eski kip kodu birim test edilebilir tespit fonksiyonuyla ayrı; görsel kontrol: ikonlar üstte, tıklama geçiyor.
- [x] T0.3 Monitör başına düz renk pencere (her monitörde farklı renk)
  Dosyalar: src/win/desktop.rs, src/main.rs | Bağımlılık: T0.2 | Model: Sonnet
  Kabul: tüm monitörlerde farklı renk, doğru boyut; görsel kontrol: renkler doğru monitörde.
- [x] T0.4 Temiz çıkış + orijinal duvar kağıdı geri yükleme + mutex tek örnek
  Dosyalar: src/main.rs, src/win/desktop.rs | Bağımlılık: T0.3 | Model: Sonnet
  Kabul: çıkışta masaüstü eski haline döner; ikinci örnek açılmıyor; görsel kontrol: çıkış sonrası siyah/boş kalmıyor.
- [x] T0.5 Monitör tak/çıkar (WM_DISPLAYCHANGE) ile pencereleri yeniden kur
  Dosyalar: src/win/monitors.rs, src/win/desktop.rs | Bağımlılık: T0.4 | Model: Opus
  Kabul: ekran takılıp çıkarılınca pencere seti güncelleniyor, çökme yok; görsel kontrol: tak/çıkar denemesi.
- [x] T0.6 Config yazma/okuma (%APPDATA%, Unicode güvenli yol) + imzasız exe/antivirüs/HKCU Run notları
  Dosyalar: src/config.rs, src/win/autostart.rs | Bağımlılık: T0.4 | Model: Sonnet
  Kabul: Türkçe karakterli kullanıcı yolunda config oluşuyor/okunuyor; ondalık/virgül sorunu yok; sonuçlar DECISIONS/README'ye not.

## F1 Çekirdek
- [x] T1.1 wgpu cihaz/adapter seçimi (gpu=auto/integrated/discrete), açık hata + temiz çıkış
  Dosyalar: src/render/device.rs | Bağımlılık: T0.4 | Model: Sonnet
  Kabul: LowPower adapter seçiliyor ve loglanıyor; adapter yoksa hata penceresi/mesajı.
- [x] T1.2 Pencere başına swapchain, düz renk render
  Dosyalar: src/render/surface.rs, src/render/mod.rs | Bağımlılık: T1.1, T0.3 | Model: Sonnet
  Kabul: her monitörde wgpu ile temizleme rengi; yeniden boyutlandırma/tak-çıkar sonrası sürüyor.
- [x] T1.3 Gömülü OFL font ekleme ve glyph atlas üretimi
  Dosyalar: assets/font/*, src/render/atlas.rs | Bağımlılık: T1.1 | Model: Sonnet
  Kabul: font lisans dosyasıyla repoda (indirmeden önce kullanıcıdan onay al, kaynak ve boyutu belirt); atlas açılışta üretiliyor; birim test: glyph sayısı/ölçüler.
- [x] T1.4 Hücre ızgarası modeli (DPI ölçekli) ve sahne dokusu (Geçiş 1 iskeleti)
  Dosyalar: src/render/scene_pass.rs | Bağımlılık: T1.2 | Model: Sonnet
  Kabul: monitör başına hücre doku boyutu doğru; birim test: hücre sayısı hesabı.
- [x] T1.5 ASCII geçişi (Geçiş 2): rampa→glyph, atlas örnekleme, renk
  Dosyalar: shaders/ascii.wgsl, src/render/ascii_pass.rs | Bağımlılık: T1.3, T1.4 | Model: Opus
  Kabul: test gradyanı glyph rampasıyla görünüyor; görsel kontrol: net glyph, doğru hücre oranı.
- [x] T1.6 Gürültü (WGSL + CPU eşleniği), glyph "kaynama" (sınıf içi hash)
  Dosyalar: shaders/noise.wgsl, src/noise.rs, src/rng.rs | Bağımlılık: T1.5 | Model: Sonnet
  Kabul: CPU/GPU gürültü aynı tohumla tutarlı (birim test); `--seed` çalışıyor.
- [x] T1.7 Dünya modeli (monitör birleşimi), `--fake-monitors`
  Dosyalar: src/world.rs, src/main.rs | Bağımlılık: T0.1 | Model: Opus
  Kabul: birim testler (birleşim, geçiş, sınır normali, boşluklu/dikey kaydırmalı yerleşim); sahte 3'lü yerleşim pencerede çiziliyor.
- [x] T1.8 Sabit adımlı sim döngüsü ve Scene trait
  Dosyalar: src/sim/mod.rs | Bağımlılık: T1.7, T1.6 | Model: Sonnet
  Kabul: 30 Hz sabit adım, çizimden bağımsız; birim test: dt birikimi.
- [x] T1.9 Duraklatma kuralları (tam ekran, kilit, ekran kapalı, pil tasarrufu), olay güdümlü
  Dosyalar: src/win/power.rs | Bağımlılık: T1.2 | Model: Opus
  Kabul: tam ekran uygulamada o monitör durur; hepsi duruyorsa sim de durur; duraklatılmışken CPU ~%0 (bench).
- [x] T1.10 Frame blend + bloom (config'den aç/kapa)
  Dosyalar: shaders/post.wgsl, src/render/post.rs | Bağımlılık: T1.5 | Model: Sonnet
  Kabul: iz ve bloom görünür/kapanır; maliyet PERF.md'ye yazılır.
- [x] T1.11 Config tam şema + tray (sahne seç, HUD, çıkış, otomatik başlangıç)
  Dosyalar: src/config.rs, src/win/tray.rs | Bağımlılık: T0.6 | Model: Sonnet
  Kabul: tray'den sahne değişir, config yazılır; HKCU Run açılıp kapanıyor.
- [x] T1.12 `--bench N` ve uyarlanır kalite kademeleri (histerezis)
  Dosyalar: src/bench.rs, src/quality.rs | Bağımlılık: T1.10 | Model: Opus
  Kabul: bench ort/p99/CPU/RAM çıktısı; birim test: histerezis; PERF.md'ye ilk satırlar. Tag v0.1-core (onaylı).
- [x] T1.13 HUD (`fish · letters · fps`), varsayılan kapalı
  Dosyalar: src/render/hud.rs | Bağımlılık: T1.5, T1.11 | Model: Haiku
  Kabul: tray'den açılınca köşede soluk metin.

- [x] T1.14 İmza metni (sağ alt köşe, `signature` config, STYLE §9.1)
  Dosyalar: src/render/hud.rs, src/config.rs | Bağımlılık: T1.13 | Model: Haiku
  Kabul: sağ alt monitörün sağ alt köşesinde soluk imza; config ile kapanır; görsel kontrol: köşe hizası.

## F2 Karadelik
- [x] T2.1 Karadelik genomu ve shader iskeleti (disk düzlemi dönüşümü, yarıçap/açı)
  Dosyalar: src/sim/blackhole.rs, shaders/blackhole.wgsl | Bağımlılık: T1.12 | Model: Opus
  Kabul: disk görünür, ω∝r^-1.5; bench kaydı.
- [x] T2.2 Lensleme + foton halkası + arka yarı halka
  Dosyalar: shaders/blackhole.wgsl | Bağımlılık: T2.1 | Model: Opus
  Kabul: arka yarı gölge üstünde halka; görsel kontrol.
- [x] T2.3 Doppler, sıcaklık→renk/yoğunluk, paletler, jet
  Dosyalar: shaders/blackhole.wgsl | Bağımlılık: T2.2 | Model: Sonnet
  Kabul: Doppler asimetrisi; üç palet; jet var/yok.
- [x] T2.4 Kıvılcımlar, madde akıntısı, parlama+şok halkası olayları (Poisson)
  Dosyalar: shaders/blackhole.wgsl, src/sim/blackhole.rs | Bağımlılık: T2.3 | Model: Sonnet
  Kabul: olaylar rastgele aralıkla; bench aşılmıyor.
- [x] T2.5 Çoklu ekran yerleşimi (placement/others, basit yıldız alanı)
  Dosyalar: src/sim/blackhole.rs, shaders/stars.wgsl | Bağımlılık: T2.4, T1.7 | Model: Sonnet
  Kabul: karadelik yalnız seçilen monitörde; diğerlerinde sönük yıldız; kademe düşüşü çalışıyor. Tag v0.2-blackhole.

## F3 Akvaryum
- [x] T3.1 Balık genomu + omurga zinciri (lider-takipçi) CPU sim, SoA
  Dosyalar: src/sim/aquarium.rs, src/sim/fish.rs | Bağımlılık: T1.12 | Model: Opus
  Kabul: birim test: segment uzunluğu korunur; `--seed` tekrarlanır.
- [x] T3.2 Yönlendirme (gezinme gürültüsü, kaçınma, dünya sınırı, kişilik)
  Dosyalar: src/sim/steering.rs | Bağımlılık: T3.1, T1.7 | Model: Opus
  Kabul: balıklar sınırdan çıkmaz, birbirinden kaçınır; bitişik monitörler arası geçer (birim test: sahte yerleşim).
- [x] T3.3 Balık render: kesit elipslerinden gövde, ışık, derinlik
  Dosyalar: shaders/aquarium.wgsl | Bağımlılık: T3.1 | Model: Opus
  Kabul: gövde 3B görünür, dönüşte ön/yan doğru; bench kaydı.
- [x] T3.4 Yüzme dalgası, kuyruk, yüzgeçler (ışınlar, seyrelme)
  Dosyalar: src/sim/fish.rs, shaders/aquarium.wgsl | Bağımlılık: T3.3 | Model: Opus
  Kabul: STYLE §10 maddeleri; görsel kontrol.
- [x] T3.5 Desen (koi/japon türleri), göz/ağız, pul parıltısı
  Dosyalar: shaders/aquarium.wgsl | Bağımlılık: T3.3 | Model: Sonnet
  Kabul: her koi farklı; türler ayırt edilir.
- [x] T3.6 Yosun verlet zincirleri (salınım)
  Dosyalar: src/sim/algae.rs | Bağımlılık: T3.1 | Model: Sonnet
  Kabul: akıntı ve balık dalgasıyla salınır; bench kaydı.
- [x] T3.7 Yosun yeme (acıkma, ısırma, yeniden büyüme) ve %5 kapısı
  Dosyalar: src/sim/algae.rs, src/config.rs | Bağımlılık: T3.6, T3.2 | Model: Sonnet
  Kabul: maliyet %5'i aşarsa algae_eating varsayılan kapalı; PERF.md satırı.
- [x] T3.8 Kabarcıklar, kum zemin, kostik ışık
  Dosyalar: shaders/aquarium.wgsl | Bağımlılık: T3.3 | Model: Sonnet
  Kabul: bench bütçe içinde. Tag v0.3-aquarium.

## F4 Yıldızlar
- [x] T4.1 Paralaks katmanları, parıldama, renk sıcaklığı (karadelik others ile ortak kod)
  Dosyalar: shaders/stars.wgsl, src/sim/stars.rs | Bağımlılık: T1.12 | Model: Sonnet
  Kabul: dünya koordinatında sürekli kayma; bench ≪ 2 ms.
- [x] T4.2 Samanyolu bandı + bulutsu
  Dosyalar: shaders/stars.wgsl | Bağımlılık: T4.1 | Model: Sonnet
  Kabul: görsel kontrol; bench kaydı.
- [x] T4.3 Kayan yıldız ve kuyruklu yıldız (monitörler arası)
  Dosyalar: src/sim/stars.rs, shaders/stars.wgsl | Bağımlılık: T4.1 | Model: Sonnet
  Kabul: Poisson zamanlı; sınırdan kesintisiz. Tag v0.4-stars.

## F5 Fenerler
- [x] T5.1 Fener genomu, doğum (Poisson + festival dalgası), kaldırma+rüzgar fiziği
  Dosyalar: src/sim/lanterns.rs | Bağımlılık: T1.12, T1.7 | Model: Opus
  Kabul: birim test: ömür, rüzgar yükseklik bağımlılığı; `--seed` tekrarlanır.
- [x] T5.2 Fener render: alev titremesi, parıltı, ip, derinlik, sönme
  Dosyalar: shaders/lanterns.wgsl | Bağımlılık: T5.1 | Model: Sonnet
  Kabul: bench kaydı; görsel kontrol.
- [x] T5.3 İsteğe bağlı tepe/ağaç silueti ve su yansıması (varsayılan kapalı)
  Dosyalar: shaders/lanterns.wgsl | Bağımlılık: T5.2 | Model: Sonnet
  Kabul: maliyet ölçülür; bütçeyi aşarsa kapalı. Tag v0.5-lanterns.

## F6 Cila
- [x] T6.1 Otomatik başlangıç cilası ve pil/güç davranışı doğrulaması
  Dosyalar: src/win/autostart.rs, src/win/power.rs | Bağımlılık: T1.11 | Model: Sonnet
  Kabul: kullanıcı açınca HKCU Run yazılır, kapatınca silinir.
- [x] T6.2 Sürüm zip'i (release script) + SHA256
  Dosyalar: scripts/release.ps1 | Bağımlılık: T6.1 | Model: Sonnet
  Kabul: zip içinde exe, LICENSE, font lisansı, README; kişisel yol içermiyor.
- [x] T6.3 Tüm sahnelerin PERF.md tablosu (iki GPU, pil/priz) ve README görselleri
  Dosyalar: docs/PERF.md, README.md | Bağımlılık: T6.2 | Model: Haiku
  Kabul: tablo dolu; görseller kullanıcının kendi kaydı; GitHub release (onaylı). Tag v1.0.

## F7 Glif kalitesi
- [x] T7.1 Kenar yönlü glif (Sobel, - | / \) ascii.wgsl'de
  Dosyalar: shaders/ascii.wgsl | Bağımlılık: T6.3 | Model: Sonnet
  Kabul: build+clippy+test temiz; bench 600 ort <= 22 ms (ölçüm 17.1 ms). Görsel kontrol kullanıcıda.
- [x] T7.3 OLED/AMOLED dereceleri (config oled=0..3, tepsi menüsü): 0 kapalı, 1 hafif, 2 orta, 3 tam siyah
  Dosyalar: shaders/ascii.wgsl, src/config.rs, src/win/tray.rs, src/render/ | Bağımlılık: T7.1 | Model: Sonnet
  Kabul: derece arttıkça ekran koyulaşır (ölçüm ort. maks-kanal 12,4 → 7,6 → 3,3; kapalı 20,5). Varsayılan 0.
- [x] T7.4 Karadelik ışın izleme (Schwarzschild), balık türü/yoğunluk/x1.3, yosun x1.5 ve yeme, imza her monitörde (D24-D25), kum sabit yükseklik
  Dosyalar: shaders/blackhole.wgsl, shaders/aquarium.wgsl, src/sim/, src/win/ | Kabul: build+clippy+test temiz; bench karadelik ort 20.5 ms. Görsel kontrol kullanıcıda.
- [x] T7.9 Monitör tak/çıkar, pencere değişimi, Explorer ve GPU kurtarma (D31)
  Dosyalar: src/win/placement.rs, src/win/, src/render/, src/sim/aquarium.rs
- [x] T7.10 Fener sahnesi yıldızları kayar ve titrer (shaders/lanterns.wgsl)
- [x] T7.11 v1.1 paketi: kişisel yol temizliği ve paket kontrolü (scripts/release.ps1)
