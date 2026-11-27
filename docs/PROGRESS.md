# PROGRESS

## Son durum
- F0 kodu tamam (T0.1–T0.6): monitör başına düz renk pencere (Progman çocuğu, Modern kip), temiz çıkış (pencereler yok edilir + duvar kağıdı yeniden çizdirilir), mutex tek örnek, WM_DISPLAYCHANGE uzlaştırma (`reconcile` birim testli), config (%APPDATA%\ascii-bg, Türkçe karakterli yolda yazma/okuma çalıştı), HKCU Run aç/kapa (`--autostart on|off` çalıştı).
- Bu makinede 2 monitör algılandı, kip Modern. Legacy kip bu makinede test edilemedi (doğrulanmadı).
- Kullanıcı görsel testi bekliyor: `--embed-test` (15 sn). F0 geçilmeden F1'e başlanmaz.

## Sıradaki adım
F0 görsel testi sonucu → T1.1 (docs/ROADMAP.md)

## Log
- 2026-11-27: planlama dokümanları ve iskelet üretildi.
- 2026-11-27: T0.1 monitör numaralandırma. T0.2 gömme spike. T0.3–T0.6 pencere seti, temiz çıkış, mutex, display change, config, autostart.
