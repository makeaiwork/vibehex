//! VibeHex's Hungarian strings: its lab cards and the Labs page's own words.
//! Hex's strings said with VibeHex's name are in [`super::naming`].
//! Assistant, Files, About and the first-run setup stay English here for
//! now (the owner's answer of 2026-11-30).

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, &str)] = &[
    ("Names in the window you're dictating into help VibeHex spell them. History keeps them with the dictation", "A diktálás célablakában lévő nevek segítenek a VibeHexnek helyesen leírni őket. Az Előzmények a diktálással együtt megőrzik őket"),
    ("Enhanced screen vocabulary", "Továbbfejlesztett képernyő-szókincs"),
    ("Enhanced cursor context", "Továbbfejlesztett kurzorkörnyezet"),
    ("AI cleanup uses the text around the cursor to spell names and terms right and fit where it pastes.", "Az MI-tisztítás a kurzor körüli szöveget használja, hogy helyesen írja a neveket és kifejezéseket, és illeszkedjen a beillesztés helyéhez."),
    ("Clean up on your own server", "Tisztítás saját szerveren"),
    ("Vocabulary text view", "A Szókincs szövegnézete"),
    ("Russian vibe coding", "Orosz vibe coding"),
    ("Add to vocabulary from a selection", "Hozzáadás a Szókincshez kijelölésből"),
    ("Cleanup progress", "A tisztítás állapota"),
    ("Files", "Fájlok"),
    ("Stop shortcut", "Leállító billentyűparancs"),
    ("Collapsible sidebar", "Összecsukható oldalsáv"),
    ("Listen to the recording", "A felvétel meghallgatása"),
    ("Lower every app", "Minden alkalmazás halkítása"),
    ("Rewrite dictations with OpenRouter or a local server such as LM Studio or Ollama, set up in Output", "A diktálások átírása OpenRouterrel vagy helyi szerverrel, például LM Studióval vagy Ollamával; beállítás a Kimenet részben"),
    ("Edit the whole Vocabulary as text, one term per line as Term | sounds like, to paste, fix, or delete many terms at once", "A teljes Szókincs szerkesztése szövegként, soronként egy kifejezéssel Term | sounds like formában, hogy egyszerre sok kifejezést illesszen be, javítson vagy töröljön"),
    ("Adds 91 terms such as Claude Code, GitHub, and MCP, Russian word fixes, and cleanup instructions to your settings, and turns on Clean up with AI. Off takes back the terms, fixes, and instructions", "91 kifejezést (például Claude Code, GitHub és MCP), orosz szójavításokat és tisztítási utasításokat ad a beállításaihoz, és bekapcsolja a Tisztítás MI-vel funkciót. Kikapcsolva visszaveszi a kifejezéseket, a javításokat és az utasításokat"),
    ("Select a misheard word in any app and press a shortcut to add it to Vocabulary with its right spelling, which also replaces the selection where the text can be edited", "Jelöljön ki egy félrehallott szót bármelyik alkalmazásban, és egy billentyűparanccsal adja hozzá a Szókincshez a helyes írásmódjával; ahol a szöveg szerkeszthető, a kijelölést is lecseréli"),
    ("While AI cleanup takes a while, a bar in place of the HUD shows how far it is, with Paste now to paste the part already cleaned and the rest as transcribed", "Ha az MI-tisztítás tovább tart, a kijelző helyén egy sáv mutatja, hol tart; a Beillesztés most a már megtisztított részt és a többit átírt formában illeszti be"),
    ("Drop audio and video files to transcribe them, clean them up, and rework the text with your own requests", "Húzzon be hang- és videofájlokat, hogy átírja, megtisztítsa és saját kéréseivel átdolgozza a szövegüket"),
    ("Another key, such as Return, finishes a dictation and pastes it, while your shortcut starts it", "Egy másik billentyű, például a Return befejezi és beilleszti a diktálást, a billentyűparancsa pedig elindítja"),
    ("A button beside the logo folds the sidebar into a narrow column of icons, so the pane gets the room", "A logó melletti gomb keskeny ikonoszloppá csukja össze az oldalsávot, így a panel kapja a helyet"),
    ("Play a meeting or a file from its transcript: Play beside the requests opens a player, the line playing lights up, and a click on a line plays from there", "Megbeszélés vagy fájl lejátszása az átiratából: a kérések melletti Lejátszás lejátszót nyit, az éppen szóló sor kiemelődik, és egy sorra kattintva onnan szól tovább"),
    ("Mute and Lower audio turn down every app, Podcasts and browsers too, when macOS can't set your output's volume, such as a monitor's. Needs system audio access", "A Némítás és a Hang halkítása minden alkalmazást lehalkít, a Podcastokat és a böngészőket is, ha a macOS nem tudja állítani a kimenet hangerejét, például egy monitorét. Rendszerhang-hozzáférés kell hozzá"),
    ("Turned on ({})", "Bekapcsolva ({})"),
    ("Added in VibeHex", "A VibeHexben hozzáadva"),
    ("Reworked in VibeHex", "A VibeHexben átdolgozva"),
    ("Writing notes with {}…", "Jegyzetek írása ezzel: {}…"),
    ("Dictations under a few words paste right away, without AI cleanup", "A csak néhány szavas diktálások azonnal beillesztődnek, MI-tisztítás nélkül"),
    ("Shorter than, in words", "Rövidebb, mint (szóban)"),
    ("Lets VibeHex turn down apps macOS can't, such as on a monitor", "Lehetővé teszi, hogy a VibeHex lehalkítsa azokat az alkalmazásokat, amelyeket a macOS nem tud, például monitoron"),
    ("Russian and English, with punctuation. A small download", "Orosz és angol, írásjelekkel. Kis letöltés"),
    ("Russian, English and 19 more, Kazakh and Uzbek among them", "Orosz, angol és még 19 nyelv, köztük a kazah és az üzbég"),
    ("Over 70 languages in small downloads, and it reads your vocabulary", "Több mint 70 nyelv kis letöltésekben, és a szótáradat is olvassa"),
    ("Tuned for Russian with IT terms. A small download", "IT-kifejezésekkel teli orosz beszédre hangolva. Kis letöltés"),
];
