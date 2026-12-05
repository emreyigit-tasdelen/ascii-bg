# CLAUDE.md — ascii-bg (kurallar)

Windows için gerçek zamanlı prosedürel ASCII canlı duvar kağıdı. Rust + wgpu + WGSL + windows-rs.

## Oturum başı
- Yalnızca bunları oku: bu dosya, `docs/PROGRESS.md`, `docs/ROADMAP.md`'deki ilgili görev.
- Kod tabanını TAMAMEN okuma. `rg`/Grep ile bul, yalnız gereken satır aralığını oku.
- Modül sınırları: `docs/ARCHITECTURE.md` tablosu. Görsel kurallar: `docs/STYLE.md`. Sahne: `docs/scenes/*.md`.
- Kararlar `docs/DECISIONS.md`'de; yeniden tartışma, değiştirmek gerekirse yeni ADR ekle.

## Kod kuralları
- Dosya tek sorumluluklu, ~300 satırın altında. Görev ≤ ~200 satır değişiklik.
- Karede sıfır heap tahsisi; tamponlar açılışta ayrılır. Ajan verisi SoA.
- Hücre başına hesap shader'da; CPU'da hücre döngüsü YOK.
- Sim sabit adımlı (30 Hz), çizimden bağımsız. Duraklatılmışken olay bekle, polling yok.
- Win32'de yalnız W API'leri; yollar Unicode güvenli; sayı/metin yerel ayardan bağımsız.
- Monitör sırası/birincilliği `DISPLAYn`'den çıkarılmaz (konum + PRIMARY bayrağı).
- Hazır animasyon/sprite/döngü YOK: genom + gürültü + basit fizik. Tohum OS entropisi, `--seed N`.
- Referans işlerin kodunu/görselini açma, kopyalama.
- Renderer `src/render/` arkasında soyut kalır.
- Kişisel yol, kullanıcı adı, e-posta, anahtar/token koda ve dokümana YAZMA (`%APPDATA%`, `%LOCALAPPDATA%` kullan).

## Komutlar
- Derle: `cargo build --release`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Test: `cargo test`
- Ölçüm: `cargo run --release -- --bench 600`
- Sahte monitör: `cargo run --release -- --fake-monitors "1920x1080+0+0,1920x1080+1920+0"`
- Precommit: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/precommit-check.ps1`

## Görev akışı
1. Görevi uygula → build + clippy + test + (gerekirse) `--bench`.
2. ROADMAP'te `[x]`, PROGRESS.md'ye 1 satır, "Sıradaki adım"ı güncelle.
3. Precommit kontrolü → TEK commit: `T<id>: <özet>`. Kilometre taşında tag (`v0.1-core`...).
4. Dur. En fazla 5 satır rapor: ne yapıldı, ölçümler, kullanıcının yapacağı 1–3 maddelik görsel kontrol, sıradaki görev.
5. Kabul kriteri sağlanmıyorsa commit atma, nedenini yaz.
- Görsel doğrulamayı model yapamaz; "doğrulandı" deme, kontrol listesi ver.
- Bütçeyi aşan özellik config'de varsayılan kapalı olur; maliyet `docs/PERF.md`'ye yazılır.

## Hata olursa
- Önce `git diff` ve `git log --oneline -5`. 2 düzeltme denemesinde olmazsa `git restore .` veya `git revert <sha>`. Kodu baştan elle yeniden yazma.

## Git / güvenlik
- Public repo. Onaysız push, repo açma, tag push YOK.
- GitHub CI/Actions ASLA kullanma/ekleme (D29). Doğrulama yerelde; push/tag vb. yalnızca kullanıcı onayıyla, işin sonunda.
- Commit mesajlarına `Co-Authored-By: Claude` veya "Generated with Claude Code" ekleme.
- `*.local.md`, `.env*`, `*.exe`, loglar, yerel config commit edilmez.
- Kısa yanıt ver; yazdığın kodu sohbete geri basma.
