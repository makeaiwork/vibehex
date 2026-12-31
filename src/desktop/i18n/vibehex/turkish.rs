//! VibeHex's Turkish strings: its lab cards and the Labs page's own words.
//! Hex's strings said with VibeHex's name are in [`super::naming`].
//! Assistant, Files, About and the first-run setup stay English here for
//! now (the owner's answer of 2026-11-30).

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, &str)] = &[
    ("Names in the window you're dictating into help VibeHex spell them. History keeps them with the dictation", "Dikte ettiğiniz penceredeki adlar, VibeHex'in bunları doğru yazmasına yardımcı olur. Geçmiş bunları dikteyle birlikte saklar"),
    ("Enhanced screen vocabulary", "Gelişmiş ekran kelime listesi"),
    ("Enhanced cursor context", "Gelişmiş imleç bağlamı"),
    ("AI cleanup uses the text around the cursor to spell names and terms right and fit where it pastes.", "Yapay zekâ temizliği, adları ve terimleri doğru yazmak ve yapıştırdığı yere uymak için imlecin çevresindeki metni kullanır."),
    ("Clean up on your own server", "Kendi sunucunuzda temizleme"),
    ("Vocabulary text view", "Kelime listesi metin görünümü"),
    ("Russian vibe coding", "Rusça vibe coding"),
    ("Add to vocabulary from a selection", "Seçimden kelime listesine ekle"),
    ("Cleanup progress", "Temizleme ilerlemesi"),
    ("Files", "Dosyalar"),
    ("Stop shortcut", "Durdurma kısayolu"),
    ("Collapsible sidebar", "Daraltılabilir kenar çubuğu"),
    ("Listen to the recording", "Kaydı dinle"),
    ("Lower every app", "Her uygulamanın sesini kıs"),
    ("Rewrite dictations with OpenRouter or a local server such as LM Studio or Ollama, set up in Output", "Dikteleri OpenRouter veya LM Studio ya da Ollama gibi yerel bir sunucuyla yeniden yazın; Çıktı bölümünden ayarlanır"),
    ("Edit the whole Vocabulary as text, one term per line as Term | sounds like, to paste, fix, or delete many terms at once", "Kelime listesinin tamamını metin olarak düzenleyin; her satırda bir terim, Term | sounds like biçiminde. Böylece birçok terimi aynı anda yapıştırabilir, düzeltebilir veya silebilirsiniz"),
    ("Adds 91 terms such as Claude Code, GitHub, and MCP, Russian word fixes, and cleanup instructions to your settings, and turns on Clean up with AI. Off takes back the terms, fixes, and instructions", "Ayarlarınıza Claude Code, GitHub ve MCP gibi 91 terim, Rusça kelime düzeltmeleri ve temizleme talimatları ekler; Yapay zekâ ile temizle'yi açar. Kapatıldığında terimleri, düzeltmeleri ve talimatları geri alır"),
    ("Select a misheard word in any app and press a shortcut to add it to Vocabulary with its right spelling, which also replaces the selection where the text can be edited", "Herhangi bir uygulamada yanlış duyulmuş bir kelimeyi seçip bir kısayola basarak doğru yazımıyla Kelime listesine ekleyin; metin düzenlenebiliyorsa seçim de değiştirilir"),
    ("While AI cleanup takes a while, a bar in place of the HUD shows how far it is, with Paste now to paste the part already cleaned and the rest as transcribed", "Yapay zekâ temizliği uzun sürdüğünde göstergenin yerinde bir çubuk ne kadar ilerlediğini gösterir; Şimdi yapıştır, temizlenen kısmı ve kalanını yazıya döküldüğü gibi yapıştırır"),
    ("Drop audio and video files to transcribe them, clean them up, and rework the text with your own requests", "Ses ve video dosyalarını bırakarak yazıya dökün, temizleyin ve metni kendi isteklerinizle yeniden işleyin"),
    ("Another key, such as Return, finishes a dictation and pastes it, while your shortcut starts it", "Return gibi başka bir tuş dikteyi bitirip yapıştırır; kısayolunuz ise dikteyi başlatır"),
    ("A button beside the logo folds the sidebar into a narrow column of icons, so the pane gets the room", "Logonun yanındaki düğme kenar çubuğunu dar bir simge sütununa daraltır, böylece alan bölmeye kalır"),
    ("Play a meeting or a file from its transcript: Play beside the requests opens a player, the line playing lights up, and a click on a line plays from there", "Bir toplantıyı veya dosyayı dökümünden oynatın: isteklerin yanındaki Oynat bir oynatıcı açar, çalan satır vurgulanır ve bir satıra tıklamak oradan oynatır"),
    ("Mute and Lower audio turn down every app, Podcasts and browsers too, when macOS can't set your output's volume, such as a monitor's. Needs system audio access", "Sessize al ve Sesi kıs, macOS çıkışınızın ses düzeyini (örneğin bir monitörün) ayarlayamadığında Podcast'ler ve tarayıcılar dahil her uygulamanın sesini kısar. Sistem sesi erişimi gerekir"),
    ("Turned on ({})", "Açık ({})"),
    ("Added in VibeHex", "VibeHex'te eklendi"),
    ("Reworked in VibeHex", "VibeHex'te yeniden işlendi"),
    ("Writing notes with {}…", "Notlar {} ile yazılıyor…"),
    ("Dictations under a few words paste right away, without AI cleanup", "Birkaç kelimeden kısa dikteler, yapay zekâ temizliği olmadan hemen yapıştırılır"),
    ("Shorter than, in words", "Şundan kısa, kelime olarak"),
    ("Lets VibeHex turn down apps macOS can't, such as on a monitor", "VibeHex'in, macOS'in kısamadığı uygulamaların sesini kısmasını sağlar, örneğin bir monitörde"),
    ("Russian and English, with punctuation. A small download", "Noktalamalı Rusça ve İngilizce. Küçük bir indirme"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Rusça, İngilizce ve 19 dil daha; Kazakça ve Özbekçe de var"),
    ("Over 70 languages in small downloads, and it reads your vocabulary", "Küçük indirmelerle 70'ten fazla dil; sözlüğünüzü de okur"),
    ("Tuned for Russian with IT terms. A small download", "BT terimli Rusça için ayarlandı. Küçük bir indirme"),
];
