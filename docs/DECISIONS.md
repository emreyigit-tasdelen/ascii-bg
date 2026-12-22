# DECISIONS (kısa ADR'ler)

Biçim: Karar · Gerekçe · Reddedilen. Yeniden tartışılmaz; değişirse yeni ADR eklenir.

## D1 Dil: Rust
- Gerekçe: sıfır GC, karede sıfır tahsis kontrolü, küçük tek exe, windows-rs ve wgpu olgun.
- Reddedilen: Python/Electron/HTML-WebGL/Lively-Wallpaper Engine host'u (ağır, bağımlı, ≤100 MB RAM bütçesini zorlar; referanslar çevrimdışı video üretir, biz gerçek zamanlıyız).

## D2 Grafik: wgpu (DX12, yedek Vulkan) + WGSL
- Gerekçe: tek API'yle Intel/NVIDIA/AMD; shader'da tüm hücre işi.
- Reddedilen: ham D3D11 (F1 ölçümü bütçeyi aşarsa YALNIZ `render/` bu yöne taşınır; arayüz bunun için soyut).

## D3 Render: iki geçiş (hücre çözünürlüğü → ASCII)
- Gerekçe: sahne mantığı ucuz (az piksel), glyph çözünürlüğü yalnız son geçişte.
- Reddedilen: tam çözünürlükte sahne + sonradan ASCII (GPU maliyeti ≈ 50× daha fazla).

## D4 Hücre başına iş GPU'da, CPU yalnız ajan sim
- Gerekçe: CPU sim ≤ 1 ms/kare bütçesi; tek küçük tampon yüklemesi.
- Reddedilen: CPU'da ASCII ızgara üretip doku yüklemek.

## D5 Sabit adımlı sim (30 Hz), çizimden bağımsız
- Gerekçe: deterministik `--seed`, çizim hızı değişse sim tutarlı.
- Reddedilen: kareye bağlı değişken dt.

## D6 Hiçbir donanım varsayılmaz; kademeli kalite
- Gerekçe: bütçe donanıma değil kareye bağlı (≤ 2 ms GPU/monitör); histerezisli otomatik kademe.
- Reddedilen: sabit "ultra" ayar; donanım listesine göre profil.

## D7 GPU politikası: LowPower varsayılan, `gpu = auto|integrated|discrete`
- Gerekçe: hibrit GPU'lu dizüstünde ayrık GPU'yu uyandırmak pil/ısı maliyetidir; duvar kağıdı için tümleşik yeterli.
- Not: adaptörler arası kopya maliyeti F0/F1'de ölçülecek; gerekirse monitör başına cihaz (bu ADR güncellenir).
- Reddedilen: NvOptimusEnablement/AmdPowerXpressRequestHighPerformance dışa aktarımı.

## D8 Masaüstü gömme: çalışma anı hiyerarşi tespiti
- Gerekçe: 24H2+'da SHELLDLL_DefView Progman altında kalıyor; sürüm numarasına değil gerçek hiyerarşiye bakmak daha sağlam.
- Reddedilen: Windows sürümüne göre sabit dallanma; her monitöre tek dev pencere (DPI/gap sorunları).
- Doğrulama: F0 spike; sonuç buraya işlenir.

## D9 Monitör başına bir pencere, ortak cihaz ve sim
- Gerekçe: farklı DPI/yenileme/yönlendirme, bağımsız duraklatma (tam ekran algısı monitör başına).
- Reddedilen: tek devasa pencere (boşluklu/dikey kaydırmalı yerleşimde boşa çizim).

## D10 Dünya = monitör dikdörtgenlerinin birleşimi, fiziksel piksel
- Gerekçe: kesintisiz geçiş, bitişik olmayan bölgeye geçiş yok; DPI'dan bağımsız tek koordinat.
- Reddedilen: monitör başına ayrı dünya + el ile devir.

## D11 Monitör kimliği: konum + PRIMARY bayrağı
- Gerekçe: `\\.\DISPLAYn` numarası sırayı/birincilliği yansıtmaz.
- Reddedilen: DISPLAYn'den sıralama.

## D12 Rastgelelik: genom + gürültü + basit fizik
- Gerekçe: iki varlık/sahne aynı olmaz; hazır animasyon/sprite/döngü yok. OS entropisi, `--seed` ile tekrarlanabilir. Varlık başına bölünebilir RNG akışı (sıralama değişse bile varlık aynı kalır).
- Reddedilen: kaydedilmiş yol, keyframe, sprite sheet.

## D13 Glyph atlas: açılışta fontdue + gömülü OFL font
- Gerekçe: çalışma anı font bağımlılığı yok, lisans temiz.
- Reddedilen: sistem fontu (makineye bağlı), SDF atlas (küçük hücrede gereksiz).

## D14 Config: TOML, `%APPDATA%\ascii-bg\config.toml`
- Gerekçe: insan okur, serde+toml. Yollar Unicode güvenli; yerel ayardan bağımsız sayı biçimi.
- Reddedilen: registry ayarları, JSON.

## D15 Tek örnek: adlandırılmış mutex
- Reddedilen: pencere sınıfı araması (yarış durumu).

## D16 Referans işlere yaklaşım: yalnız estetik ilham
- Gerekçe: lisans belirsizliği/yasağı; teknikler tarif olarak STYLE.md'de, kod sıfırdan.
- Reddedilen: referans repoları okumak/kopyalamak.

## D17 Public repo, özel lisans ("AI eğitilmez"); yalnızca OFL font
- Karar (güncellendi): MIT yerine özel kaynak-erişilebilir lisans; kullanım/değiştirme/dağıtım serbest, AI/ML eğitimi yasak. OSI "açık kaynak" değildir.
- Gerekçe: sahibinin isteği. MIT bunu yasaklayamaz. Uygulanabilirlik hukuken garanti değil (doğrulanmadı).
- Reddedilen: MIT (eğitim yasağı koyamaz).
- Kişisel veri repoya girmez, `precommit-check.ps1` zorlar; tek istisna bilinçli imza (D20).

## D20 İmza: sağ alt köşe "github.com/emreyigit-tasdelen"
- Karar: duvar kağıdının sağ alt köşesinde soluk imza; `signature = true` varsayılan, config'den kapanır.
- Gerekçe: sahibinin isteği. Reddedilen: sabit/kapatılamaz imza.

## D18 Yosun yeme maliyet kapısı
- Karar: ölçülen maliyet kare süresinin %5'ini aşarsa `algae_eating=false` varsayılan (yosun yine salınır).

## D19 Duraklatma olay güdümlü
- Gerekçe: ~%0 CPU; zamanlayıcı yoklaması yok.
- Reddedilen: periyodik yoklama.

## D21 Yüzey: DirectComposition görseli (DX12)
- Gerekçe: Progman çocuk pencerede HWND swapchain'i (DX12/Vulkan) ekrana yansımadı; IDCompositionVisual + `Commit` ile göründü. Z-sırası: DefView > bizim pencere > WorkerW (`SetWindowPos` insert-after = altına koyar).
- Reddedilen: HWND swapchain, GDI readback. Vulkan yalnız `ASCIIBG_BACKEND=vulkan` ile deneysel.

## D22 RAM bütçesi: taban + pencere başına
- Ölçüm (Iris Xe, DX12, aquarium): 640x360 tek pencere 134 MB, 1920x1080 156 MB, 2560x1440+1920x1080 ~198 MB. Çalışma kümesi taban ≈130 MB (DX12 çalışma zamanı + wgpu + sürücü gölge derleyicisi); iGPU dokuları süreç belleğinde sayılır, ≈ 3 tam çözünürlüklü doku + swapchain.
- Karar: eski "≤100 MB" hedefi bu yığınla ulaşılamaz. Yeni bütçe: ≤150 MB taban + ≤ ~40 MB / ek 1080p-eşdeğeri pencere (2 monitörde ≲ 230 MB). Kalite kademesi 2 (blend kapalı) bir tam çözünürlüklü dokuyu serbest bırakır.
- Reddedilen: yarım çözünürlüklü post dokusu (ASCII metin keskinliği bozulur), D3D11/OpenGL'e geçiş (ADR kapsamı dışı; taban yine sürücüye bağlı).

## D23 Glif seçimi: parlaklık rampası + Sobel kenar glifi
- Gerekçe: Sahne dokusu hücre başına 1 texel; kenarlar komşu yoğunluklardan (Sobel, eşik 1.0) bulunur, kenara dik `- | / \` seçilir. Maliyet: hücre başına 8 okuma, bench 600 ort 17,1 ms (bütçe içinde).
- Reddedilen: 8x8 şekil eşleştirme (alt-hücre çözünürlüklü sahne gerekir; bellek/süre maliyeti büyük). Gerekirse yeni ADR ile yeniden açılır.

## D24 İmza kapatılamaz
- Karar: imza her zaman görünür; `signature` config anahtarı ve tepsi öğesi kaldırıldı (D-imza kararını değiştirir). Eski config'teki `signature` satırı yok sayılır.
- Konum: görev çubuğunun üstünde kalsın diye alttan ~64 px (ölçekli) yukarıda; opaklık %50.

## D25 İmza her monitörde, belirgin
- Karar: imza tüm monitörlerin sağ alt köşesinde, görev çubuğu saatiyle benzer boyda (hücre 6x10 px, ~12 px saat yazısı); opaklık %90. D24'teki %50 ve tek monitör kısıtı geçersiz.
- D25 ek: İmza konumu çalışma alanından (rcWork) türetilir; ölçek ve görev çubuğu payı her karede monitörden okunur (`monitors::live_metrics`). Önceden ölçek pencere yaratılırken saklanıyordu; %175'e geçince eski ölçekle hesaplanan imza görev çubuğunun altında kalıyordu.

## D26 Karadelik: 20 sn'lik uçuş (kullanıcı referans videosu)
- Karar: karadelik referans videodaki gibi 20 sn döngüde uçar: kamera yüksekliği incl(t) (0-6 sn kenardan, 6-13 sn kutba yükselir, sonra sıyırır), yuvarlanma 0.11·sin(0.45t), disk ilk 10 sn'de büyür, jet şiddeti 18%→72%→115%, 16.4-20 sn merkezden dışa kıvılcım serpilmesi. Gölge çapı = genişliğin 1/5. Varsayılan palet "gargantua" (kırmızı→altın→sıcak beyaz, Doppler mavi/kızıl). Disk iç kenarı gölgeye değer. Madde akıntısı/şok halkası olayları shader'dan çıkarıldı.
- Not: kullanıcı, proje CLAUDE.md'sindeki "referans işe bakma" kuralını bu videolar için açıkça kaldırdı; bundan sonra verdiği videolar kare kare izlenip aynısı yapılır.

## D27 Karadelik: sabit kamera, tüm monitörlerde etki
- Karar: D26'daki uçuş hareketi (kamera yüksekliği, yuvarlanma, disk büyümesi, jet nabzı, kıvılcım patlaması) kaldırıldı; şekil sabit. Mavi jet kaldırıldı. Gölge ana monitör merkezinde; disk/ışık bükülmesi diğer monitörlere dünya koordinatıyla taşar. Yıldızlar zamanla kayar ve titrer.

## D28 Tek exe: C çalışma zamanı gömülü
- Karar: `.cargo/config.toml` ile `crt-static`; exe VCRUNTIME140.dll gerektirmez. Shader ve yazı tipi zaten `include_*` ile gömülü; dağıtım tek `ascii-bg.exe`.

## D29 GitHub CI/Actions kullanılmaz
- Karar: GitHub Actions/CI HİÇBİR ZAMAN eklenmez ve kullanılmaz (`.github/workflows` yok). Derleme, lint, test ve ölçüm yerelde yapılır.
- Push, tag, repo işlemleri ve geri alınamaz işler yalnızca kullanıcının açık onayıyla, görev sonunda yapılır.

## D30 İlk çalıştırmada Windows ile başlat açık
- Karar: config dosyası yoksa (yeni bilgisayar, ilk açılış) HKCU Run kaydı otomatik eklenir. Sonra tepsiden "Windows ile başlat" ile kapatılırsa config var olduğundan yeniden açılmaz. Kayıt exe'nin o anki yolunu tutar.

## D31 Monitör/pencere değişiminde yerleşim ve kurtarma
- Kök neden: Progman'ın orijini sola monitör eklenince kayar ve WM_DISPLAYCHANGE'ten sonra oturur. Korunan pencereler hiç taşınmıyor, yeniler eski orijine göre konuyordu (ölçülen: -3840 ve -1920; beklenen -1920 ve 0).
- Yerleşim (`win/placement.rs`): olay 400 ms beklenip uygulanır, 1,5 ve 4 sn sonra yeniden doğrulanır; çizim sürerken bekçi gerçek ekran konumunu yoklar (1 sn, sürekli başarısızsa 32 sn'ye seyrekleşir). Explorer yeniden başlaması (`TaskbarCreated`), uykudan dönüş, kilit açma ve duvar kağıdı/çalışma alanı değişimi aynı yoldan geçer. Masaüstü bulunamazsa çıkılmaz, 2 sn'de bir denenir.
- İç içe mesaj kilitlenmesi: olay işleyicileri STATE kilidini beklemez (`try_lock`).
- Duraklı (tam ekran/maksimize altındaki) pencerenin GPU kaynakları korunur; önceden silindiği için düz renk görünüyor ve karadelik merkezi kayıyordu. Bedel: duraklarken bellek boşalmaz. Sahne/efekt/ölçek değişiminde yüzey korunur, yalnız geçişler yenilenir.
- GPU hatası/cihaz kaybı süreci öldürmez; renderer 1-30 sn artan aralıkla yeniden kurulur. Hiç çizemediyse 8 denemede çıkar.
- Test: `ASCIIBG_MULTI=1` tek örnek kilidini atlar.
