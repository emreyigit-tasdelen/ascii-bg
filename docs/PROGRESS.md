# PROGRESS

## Son durum
- F0 kodu tamam (T0.1–T0.6): monitör başına düz renk pencere (Progman çocuğu, Modern kip), temiz çıkış (pencereler yok edilir + duvar kağıdı yeniden çizdirilir), mutex tek örnek, WM_DISPLAYCHANGE uzlaştırma (`reconcile` birim testli), config (%APPDATA%\ascii-bg, Türkçe karakterli yolda yazma/okuma çalıştı), HKCU Run aç/kapa (`--autostart on|off` çalıştı).
- Bu makinede 2 monitör algılandı, kip Modern. Legacy kip bu makinede test edilemedi (doğrulanmadı).
- Kullanıcı görsel testi bekliyor: `--embed-test` (15 sn). F0 geçilmeden F1'e başlanmaz.

## Sıradaki adım
F7 T7.1 (kenar glifi) ve T7.3 (OLED) bitti; kalan: kullanıcı görsel kontrolü (docs/ROADMAP.md)

- F0 görsel testi geçti (kullanıcı). T1.1–T1.6 kodlandı: wgpu (DX12, Iris Xe LowPower), swapchain, Cascadia Mono OFL atlas (yerel kopya, indirme yok), hücre dokusu + ASCII geçişi + test sahnesi (fbm). Görsel doğrulama bekliyor (`--embed-test --secs N`).

## Log
- 2026-11-27: planlama dokümanları ve iskelet üretildi.
- 2026-11-27: T0.1 monitör numaralandırma. T0.2 gömme spike. T0.3–T0.6 pencere seti, temiz çıkış, mutex, display change, config, autostart.
- 2026-11-27: F0 geçti. T1.1–T1.6 render hattı (gpu, yüzey, atlas, sahne+ascii geçişi, rng, noise).
- T1.10: post.wgsl + post.rs (blend 0.82, bloom config'ten; PERF maliyeti T1.12 bench'te ölçülecek)
- T1.14: imza github.com/emreyigit-tasdelen sağ-alt monitörde, %35 opaklık (ascii.wgsl yer paylaşımı)
- T1.13: HUD (config hud=true; 'sahne | letters N | fps F', sol üst, tray anahtarı T1.11'de)
- T1.11: tepsi simgesi (Shell_NotifyIconW, yeni crate yok): sahne/HUD/imza/başlangıç/çıkış, config.save. Not: wallpaper.rs ~495 satır, F1 sonunda bölünecek.
- T1.12: --bench N + quality.rs (4 kademe, histerezis, 5 test). İlk ölçüm PERF.md'de; RAM bütçeyi aşıyor.
- Düzeltme: gömülü kipte swapchain görünmüyordu → DirectComposition görseli + Commit, z-sırası DefView altı (D21). Ekran görüntüsüyle doğrulandı (2 monitör).
- T2.1: karadelik genomu (sim/blackhole.rs), blackhole.wgsl disk (ω∝r^-1.5), sahne seçimi (ScenePass kind), --scene bayrağı, [blackhole] config.
- T2.2: lensleme (yıldız bükülmesi), arka yarı halka, foton halkası, gölge. Ekran görüntüsüyle doğrulandı.
- T2.3: Doppler asimetrisi, 3 palet (STYLE §7), jet (%35). Ekran görüntüsüyle doğrulandı.
- T2.4: kivilcim, madde akintisi, parlama+sok halkasi (Poisson); olaylar ekran goruntusunde akinti dogrulandi
- T2.5: ana olmayan monitorlerde seyrek yildiz alani (others=stars) veya bosluk (off); ana monitorde karadelik dogrulandi, ikinci monitor tam gorulemedi
- T3.1: sim/fish.rs balik genomu (aralıklar sahne dosyasindan) + SoA omurga zinciri; 3 birim test
- T3.2: sim/steering.rs gezinme gurultusu, kacinma, dunya siniri, kisilik hizlari; 3 birim test (sahte iki monitor gecisi dahil)
- T3.3: aquarium.wgsl (kesit hacmi, STYLE §3 isik, derinlik), sim/aquarium.rs, balik paketi GPU uniform'u, sahne turu 2. Ekran goruntusunde su + 3B govdeler + monitorler arasi gecis gorundu; kuyruk/yuzgec/desen yok (T3.4-5)
- T3.4: yuzme dalgasi (omurga yanal salinim, faz hiza bagli birikir), kuyruk yelpazesi (isinli, kenarda seyrek), gogus yuzgecleri; goruntude dalgali govde ve kuyruk goruldu, yuzgecler soluk (kullanici kontrolu)
- T3.5: desen (kohaku/sanke/showa/ogon/japon/beta, UV esikli gurultu), goz, agiz, pul parilitisi; goruntude kirmizi yama, mor beta, altin ogon, goz goruldu
- T3.6: sim/algae.rs verlet yosun (kok sabit, uzunluk kisiti, akinti + balik dalgasi), shader'da yesil seritler; 2 birim test; ekranda goruldu
- T3.7: yosun yeme (hunger, hedef ucu, isirik=segment azalir, 8 sn'de geri buyur), config algae_eating (varsayilan acik); birim test
- T3.8: kabarciklar, kum zemin, kostik isik (aquarium.wgsl); goruntude goruldu; bench ort 18.5 ms. v0.3-aquarium yerel tag
- RAM: D22 ile butce taban+pencere basina olarak yeniden tanimlandi (olculen taban 134 MB); asim durumu kapandi
- T4.1: shaders/stars.wgsl 3 paralaks katmani, dunya koordinatinda kesintisiz kayma (iki monitorde dogrulandi), parildama, renk sicakligi; sim/stars.rs; scene_pass baslik her zaman yazilir
- T4.2: Samanyolu bandi + bulutsu (stars.wgsl); T4.3: kayan yildiz (Poisson 1/14 sn) ve kuyruklu yildiz (1/90 sn), dunya koordinatinda, sim/stars.rs, 2 birim test; ASCIIBG_STARS_RATE hata ayiklama carpani. Goruntude kayan yildiz izi goruldu; bulutsu biraz lekeli (kullanici gozu). v0.4-stars yerel tag
- T5.1: sim/lanterns.rs (Poisson dogum 1/5 sn, festival dalgasi ort 12 dk, kaldirma+yukseklikle artan ruzgar, omur/ust cikis), 4 birim test. T5.2: lanterns.wgsl govde+alev titremesi+halo+ip+derinlik+sonme; goruntude goruldu. Sahne turu 4; en cok 24 fener (paket siniri)
- T5.3: istege bagli tepe silueti + su yansimasi (lanterns.wgsl, [lanterns] scenery/reflection varsayilan kapali, --scenery run-only bayragi); goruntude su bandi ve yansima goruldu; maliyet gurultu icinde. v0.5-lanterns yerel tag
- T6.1-T6.3: autostart/power incelendi (degisiklik gerekmedi), scripts/release.ps1 (zip+SHA256) calisti, PERF/README guncellendi
- Temizlik: kare basina WinDesc Vec tahsisi kaldirildi (State.descs yeniden kullanilir)
- Temizlik: pencere olusturma src/win/window.rs'e tasindi (wallpaper.rs 298 satir); bench 600: ort 21.4 ms, p99 35.7, CPU %32, RAM 211 MB (2 pencere; D22 ile uyumlu: 2 monitorde <=230 MB; onceki "190" notu hataliydi)
- Duzeltme: bayraksiz calistirma artik masaustune gomulup suresiz calisir (onceden sadece monitorleri yazip cikiyordu). Normal mod (30 fps, 2 monitor): ~%7,7 tek cekirdek (~%0,6 toplam, 12 mantiksal), RAM ~200 MB
- T7.1: kenar yonlu glif (ascii.wgsl, Sobel -|/\); bench 600: ort 17.1 ms, p99 33.8, CPU %25.9, RAM 208 MB. Sekil eslestirme yapilmadi (sahne dokusu hucre basina 1 texel; alt-hucre cozunurluk gerekir)
- T7.3: OLED modu (config oled=false varsayilan, tepsi 'OLED (saf siyah)'): zemin 0, sonuk hucreler smoothstep(0.06,0.22) ile kapanir. Olcum: oled aciksa piksellerin %78'i <6, kapaliyken %0. Su dokusu hala cok soluk gorunebilir; esik ayarlanabilir
- T7.3b: OLED 4 dereceye bolundu (oled=0..3, tepsi 'OLED: kapali/hafif/orta/tam siyah'); esik hucre parlakligi x yogunluk. Olcum ort maks-kanal 20,5 (kapali) -> 12,4 / 7,6 / 3,3. Derece 3'te zemin saf siyah, balik/kabarcik/yosun net
- T7.4: karadelik hücre başına Schwarzschild ışın izleme (gölge çapı ~genişliğin 1/3'ü, Doppler, lensli disk); balık x1.3 + config fish_species/fish_density + tepsi; yosun x1.5, ısırık 2 segment; imza kapatılamaz, her monitörde, çalışma alanına göre (anlık DPI); kum alttan 13 hücre. bench ort 20.5 ms (karadelik)
- 2026-12-05: crt-static (tek exe, D28); karadelik sabit kamera + tum monitorlerde etki (D27); GitHub CI yasak, push yalniz onayla (D29)
- 2026-12-22 T7.9: monitör/pencere değişimi düzeltmesi (D31). Masaüstünde zorlama testi: kaydırılan, yok edilen pencere ve 100 art arda ekran iletisi sonrası konumlar doğru; 46 test. Gerçek kablo tak/çıkar kullanıcı kontrolünde. release.ps1 hedef klasörü cargo metadata'dan okur
- 2026-12-27 T7.10: fener sahnesinde yıldızlar sabitti; iki katmanlı kayma + titreme (lanterns.wgsl). Hareketin görünümü kullanıcı kontrolünde
- 2026-12-28: README yenilendi (ekran görüntüleri docs/images/, özellikler, kullanım)
- 2026-12-28 T7.11: v1.1 paketi (Cargo 1.1.0). release.ps1 exe'deki kişisel yolları temizler; yol ya da VCRUNTIME140 kalırsa paketi durdurur. Yayın kullanıcı onayında
