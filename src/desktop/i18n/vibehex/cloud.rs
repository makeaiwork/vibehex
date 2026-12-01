//! Strings of the cloud speech model (OpenAI gpt-transcribe): the picker's
//! Cloud section, General's key and recognition prompt, its notices, and AI
//! cleanup on OpenAI.
//! The six columns of [`super::super::TRANSLATIONS`] (Polish, Chinese
//! (Simplified), Japanese, German, Spanish, Ukrainian), then French,
//! Brazilian Portuguese, Russian, Hungarian and Turkish.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Cloud", ["Chmura", "云端", "クラウド", "Cloud", "Nube", "Хмара"]),
    ("OpenAI's speech recognition, in the cloud", ["Rozpoznawanie mowy OpenAI w chmurze", "OpenAI 的云端语音识别", "OpenAI のクラウド音声認識", "Spracherkennung von OpenAI in der Cloud", "Reconocimiento de voz de OpenAI, en la nube", "Розпізнавання мовлення OpenAI у хмарі"]),
    ("{} a minute", ["{} za minutę", "每分钟 {}", "1 分あたり {}", "{} pro Minute", "{} por minuto", "{} за хвилину"]),
    ("Text arrives after you let go", ["Tekst pojawia się po puszczeniu klawisza", "松开后才出现文字", "キーを離してから文字が届きます", "Der Text kommt nach dem Loslassen", "El texto llega cuando sueltas", "Текст з'являється після того, як відпустите"]),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", ["Twój dźwięk trafia do OpenAI razem ze słownictwem, nazwami odczytanymi z okna i podpowiedzią rozpoznawania", "你的音频会连同词汇、从窗口读取的名称和识别提示一起发送给 OpenAI", "音声は語彙、ウィンドウから読み取った名前、認識のヒントと一緒に OpenAI に送られます", "Dein Audio geht an OpenAI, mit deinem Vokabular, den aus dem Fenster gelesenen Namen und dem Erkennungshinweis", "Tu audio va a OpenAI, con tu vocabulario, los nombres leídos de la ventana y la pista de reconocimiento", "Ваше аудіо надходить до OpenAI разом зі словником, назвами, прочитаними з вікна, і підказкою розпізнавання"]),
    ("OpenAI API key", ["Klucz API OpenAI", "OpenAI API 密钥", "OpenAI API キー", "OpenAI-API-Schlüssel", "Clave de API de OpenAI", "Ключ API OpenAI"]),
    ("Save and use", ["Zapisz i użyj", "保存并使用", "保存して使う", "Speichern und verwenden", "Guardar y usar", "Зберегти й використати"]),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", ["Zapisany w pęku kluczy. Porządkowanie przez AI w OpenAI też go używa", "已保存在钥匙串中。在 OpenAI 上进行的 AI 整理也会使用它", "キーチェーンに保存済み。OpenAI での AI による整えもこれを使います", "Im Schlüsselbund gespeichert. Die KI-Bereinigung mit OpenAI nutzt ihn auch", "Guardada en el llavero. La limpieza con IA en OpenAI también la usa", "Збережено у в'язці ключів. Упорядкування ШІ в OpenAI теж його використовує"]),
    ("Required: until it is saved, a downloaded model transcribes", ["Wymagany: dopóki go nie zapiszesz, transkrybuje pobrany model", "必填：保存之前，由已下载的模型转写", "必須：保存するまでは、ダウンロード済みのモデルが文字起こしします", "Erforderlich: Bis er gespeichert ist, transkribiert ein geladenes Modell", "Obligatoria: hasta que la guardes, transcribe un modelo descargado", "Обов'язково: доки його не збережено, транскрибує завантажена модель"]),
    ("Recognition prompt", ["Podpowiedź rozpoznawania", "识别提示", "認識のヒント", "Erkennungshinweis", "Pista de reconocimiento", "Підказка розпізнавання"]),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", ["Krótka wskazówka, o czym mówisz i jak pisać nazwy, wysyłana do OpenAI razem z dźwiękiem", "简短说明你谈论的内容和名称的写法，随音频一起发送给 OpenAI", "話す内容と名前のつづりについての短いヒント。音声と一緒に OpenAI に送られます", "Ein kurzer Hinweis, worüber du sprichst und wie Namen geschrieben werden, mit dem Audio an OpenAI gesendet", "Una pista breve sobre de qué hablas y cómo se escriben los nombres, enviada a OpenAI con el audio", "Коротка підказка про те, про що ви говорите і як пишуться назви, надсилається до OpenAI разом з аудіо"]),
    ("Russian speech about software; product names in English", ["Rosyjska mowa o oprogramowaniu; nazwy produktów po angielsku", "关于软件的俄语讲话；产品名用英文", "ソフトウェアについてのロシア語。製品名は英語で", "Russische Sprache über Software; Produktnamen auf Englisch", "Habla rusa sobre software; nombres de productos en inglés", "Російська мова про програми; назви продуктів англійською"]),
    ("A hint, not instructions: OpenAI writes what it hears", ["Wskazówka, nie polecenie: OpenAI zapisuje to, co słyszy", "这是提示而非指令：OpenAI 会写下它听到的内容", "指示ではなくヒントです。OpenAI は聞こえたとおりに書きます", "Ein Hinweis, keine Anweisung: OpenAI schreibt, was es hört", "Una pista, no instrucciones: OpenAI escribe lo que oye", "Це підказка, а не інструкції: OpenAI записує те, що чує"]),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", ["OpenAI nie zdołał tego przepisać, więc zrobił to {model}: {reason}", "OpenAI 无法转写，因此由 {model} 转写：{reason}", "OpenAI で文字起こしできなかったため、{model} が行いました：{reason}", "OpenAI konnte es nicht transkribieren, also hat {model} es getan: {reason}", "OpenAI no pudo transcribirlo, así que lo hizo {model}: {reason}", "OpenAI не зміг це транскрибувати, тож це зробила {model}: {reason}"]),
    ("{model}, in place of OpenAI: {reason}", ["{model} zamiast OpenAI: {reason}", "{model}（代替 OpenAI）：{reason}", "{model}（OpenAI の代わり）：{reason}", "{model} anstelle von OpenAI: {reason}", "{model}, en lugar de OpenAI: {reason}", "{model} замість OpenAI: {reason}"]),
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", ["na koncie OpenAI skończyły się środki, doładuj je na platform.openai.com/settings/organization/billing", "你的 OpenAI 账户余额已用完，请在 platform.openai.com/settings/organization/billing 充值", "OpenAI アカウントのクレジットが残っていません。platform.openai.com/settings/organization/billing で追加してください", "dein OpenAI-Konto hat kein Guthaben mehr, lade es auf platform.openai.com/settings/organization/billing auf", "tu cuenta de OpenAI no tiene créditos, añade más en platform.openai.com/settings/organization/billing", "на акаунті OpenAI закінчилися кошти, поповніть їх на platform.openai.com/settings/organization/billing"]),
    ("OpenAI: {}", ["OpenAI: {}", "OpenAI：{}", "OpenAI：{}", "OpenAI: {}", "OpenAI: {}", "OpenAI: {}"]),
    ("OpenAI's models, with your API key", ["Modele OpenAI z twoim kluczem API", "OpenAI 的模型，使用你的 API 密钥", "OpenAI のモデル。あなたの API キーで", "Modelle von OpenAI, mit deinem API-Schlüssel", "Modelos de OpenAI, con tu clave de API", "Моделі OpenAI з вашим ключем API"]),
];

#[rustfmt::skip]
pub(in super::super) const FRENCH: &[(&str, &str)] = &[
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", "votre compte OpenAI n'a plus de crédits, ajoutez-en sur platform.openai.com/settings/organization/billing"),
    ("Cloud", "Cloud"),
    ("OpenAI's speech recognition, in the cloud", "La reconnaissance vocale d'OpenAI, dans le cloud"),
    ("{} a minute", "{} la minute"),
    ("Text arrives after you let go", "Le texte arrive quand vous relâchez"),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", "Votre audio part chez OpenAI, avec votre vocabulaire, les noms lus dans la fenêtre et l'indice de reconnaissance"),
    ("OpenAI API key", "Clé d'API OpenAI"),
    ("Save and use", "Enregistrer et utiliser"),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", "Enregistrée dans le trousseau. Le nettoyage par IA sur OpenAI l'utilise aussi"),
    ("Required: until it is saved, a downloaded model transcribes", "Obligatoire : tant qu'elle n'est pas enregistrée, un modèle téléchargé transcrit"),
    ("Recognition prompt", "Indice de reconnaissance"),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", "Un court indice sur vos sujets et l'orthographe des noms, envoyé à OpenAI avec l'audio"),
    ("Russian speech about software; product names in English", "Discours en russe sur le logiciel ; noms de produits en anglais"),
    ("A hint, not instructions: OpenAI writes what it hears", "Un indice, pas des instructions : OpenAI écrit ce qu'il entend"),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", "OpenAI n'a pas pu transcrire, alors {model} l'a fait : {reason}"),
    ("{model}, in place of OpenAI: {reason}", "{model}, à la place d'OpenAI : {reason}"),
    ("OpenAI's models, with your API key", "Les modèles d'OpenAI, avec votre clé d'API"),
    ("OpenAI: {}", "OpenAI : {}"),
];

#[rustfmt::skip]
pub(in super::super) const PORTUGUESE: &[(&str, &str)] = &[
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", "sua conta da OpenAI ficou sem créditos, adicione mais em platform.openai.com/settings/organization/billing"),
    ("Cloud", "Nuvem"),
    ("OpenAI's speech recognition, in the cloud", "O reconhecimento de fala da OpenAI, na nuvem"),
    ("{} a minute", "{} por minuto"),
    ("Text arrives after you let go", "O texto chega quando você solta"),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", "Seu áudio vai para a OpenAI, com seu vocabulário, os nomes lidos da janela e a dica de reconhecimento"),
    ("OpenAI API key", "Chave de API da OpenAI"),
    ("Save and use", "Salvar e usar"),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", "Salva nas Chaves. A limpeza com IA na OpenAI também a usa"),
    ("Required: until it is saved, a downloaded model transcribes", "Obrigatória: até ser salva, um modelo baixado transcreve"),
    ("Recognition prompt", "Dica de reconhecimento"),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", "Uma dica curta sobre o assunto e a grafia dos nomes, enviada à OpenAI com o áudio"),
    ("Russian speech about software; product names in English", "Fala em russo sobre software; nomes de produtos em inglês"),
    ("A hint, not instructions: OpenAI writes what it hears", "Uma dica, não instruções: a OpenAI escreve o que ouve"),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", "A OpenAI não conseguiu transcrever, então {model} transcreveu: {reason}"),
    ("{model}, in place of OpenAI: {reason}", "{model}, no lugar da OpenAI: {reason}"),
    ("OpenAI's models, with your API key", "Os modelos da OpenAI, com sua chave de API"),
    ("OpenAI: {}", "OpenAI: {}"),
];

#[rustfmt::skip]
pub(in super::super) const RUSSIAN: &[(&str, &str)] = &[
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", "на аккаунте OpenAI закончились деньги, пополните баланс на platform.openai.com/settings/organization/billing"),
    ("Cloud", "Облако"),
    ("OpenAI's speech recognition, in the cloud", "Распознавание речи OpenAI в облаке"),
    ("{} a minute", "{} за минуту"),
    ("Text arrives after you let go", "Текст приходит после того, как вы отпустите клавишу"),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", "Звук уходит в OpenAI вместе со словарём, названиями из окна и подсказкой для распознавания"),
    ("OpenAI API key", "Ключ API OpenAI"),
    ("Save and use", "Сохранить и использовать"),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", "Сохранён в связке ключей. ИИ-очистка через OpenAI тоже его использует"),
    ("Required: until it is saved, a downloaded model transcribes", "Обязателен: пока он не сохранён, расшифровывает скачанная модель"),
    ("Recognition prompt", "Подсказка для распознавания"),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", "Короткая подсказка о теме речи и написании названий, уходит в OpenAI вместе со звуком"),
    ("Russian speech about software; product names in English", "Русская речь о программах; названия продуктов по-английски"),
    ("A hint, not instructions: OpenAI writes what it hears", "Это подсказка, а не инструкция: OpenAI пишет то, что слышит"),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", "OpenAI не смог расшифровать, поэтому расшифровала {model}: {reason}"),
    ("{model}, in place of OpenAI: {reason}", "{model} вместо OpenAI: {reason}"),
    ("OpenAI's models, with your API key", "Модели OpenAI с вашим ключом API"),
    ("OpenAI: {}", "OpenAI: {}"),
];

#[rustfmt::skip]
pub(in super::super) const HUNGARIAN: &[(&str, &str)] = &[
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", "az OpenAI-fiókodon elfogyott a kredit, tölts fel a platform.openai.com/settings/organization/billing oldalon"),
    ("Cloud", "Felhő"),
    ("OpenAI's speech recognition, in the cloud", "Az OpenAI beszédfelismerése a felhőben"),
    ("{} a minute", "{} percenként"),
    ("Text arrives after you let go", "A szöveg az elengedés után érkezik"),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", "A hang az OpenAI-hoz kerül a szókinccsel, az ablakból olvasott nevekkel és a felismerési tippel együtt"),
    ("OpenAI API key", "OpenAI API-kulcs"),
    ("Save and use", "Mentés és használat"),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", "A kulcskarikában mentve. Az OpenAI-os MI-tisztítás is ezt használja"),
    ("Required: until it is saved, a downloaded model transcribes", "Kötelező: amíg nincs mentve, egy letöltött modell ír át"),
    ("Recognition prompt", "Felismerési tipp"),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", "Rövid tipp a témáról és a nevek írásáról, a hanggal együtt megy az OpenAI-hoz"),
    ("Russian speech about software; product names in English", "Orosz beszéd szoftverekről; a terméknevek angolul"),
    ("A hint, not instructions: OpenAI writes what it hears", "Tipp, nem utasítás: az OpenAI azt írja le, amit hall"),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", "Az OpenAI nem tudta átírni, ezért a(z) {model} tette: {reason}"),
    ("{model}, in place of OpenAI: {reason}", "{model} az OpenAI helyett: {reason}"),
    ("OpenAI's models, with your API key", "Az OpenAI modelljei a saját API-kulcsoddal"),
    ("OpenAI: {}", "OpenAI: {}"),
];

#[rustfmt::skip]
pub(in super::super) const TURKISH: &[(&str, &str)] = &[
    ("your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing", "OpenAI hesabınızda kredi kalmadı, platform.openai.com/settings/organization/billing adresinden ekleyin"),
    ("Cloud", "Bulut"),
    ("OpenAI's speech recognition, in the cloud", "OpenAI'nin bulutta konuşma tanıması"),
    ("{} a minute", "Dakikası {}"),
    ("Text arrives after you let go", "Metin bıraktıktan sonra gelir"),
    ("Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt", "Sesiniz; sözlüğünüz, pencereden okunan adlar ve tanıma ipucuyla birlikte OpenAI'ye gider"),
    ("OpenAI API key", "OpenAI API anahtarı"),
    ("Save and use", "Kaydet ve kullan"),
    ("Saved in the keychain. AI cleanup on OpenAI uses it too", "Anahtar zincirine kaydedildi. OpenAI ile yapay zekâ temizliği de bunu kullanır"),
    ("Required: until it is saved, a downloaded model transcribes", "Gerekli: kaydedilene kadar indirilmiş bir model yazıya döker"),
    ("Recognition prompt", "Tanıma ipucu"),
    ("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio", "Neden bahsettiğiniz ve adların nasıl yazıldığına dair kısa bir ipucu, sesle birlikte OpenAI'ye gönderilir"),
    ("Russian speech about software; product names in English", "Yazılım hakkında Rusça konuşma; ürün adları İngilizce"),
    ("A hint, not instructions: OpenAI writes what it hears", "Talimat değil ipucu: OpenAI duyduğunu yazar"),
    ("OpenAI couldn't transcribe it, so {model} did: {reason}", "OpenAI yazıya dökemedi, bu yüzden {model} döktü: {reason}"),
    ("{model}, in place of OpenAI: {reason}", "OpenAI yerine {model}: {reason}"),
    ("OpenAI's models, with your API key", "OpenAI'nin modelleri, API anahtarınızla"),
    ("OpenAI: {}", "OpenAI: {}"),
];
