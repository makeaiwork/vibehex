//! Hex's strings that joined two parts with a middle dot, said without
//! it: VibeHex never puts "·" between words. Where the parts were one
//! thought the dot became a comma, a full stop or brackets; where they were
//! separate facts each is a string of its own now, and the window sets them
//! apart with air (`rune_ui::lists::apart`). Hex's dotted rows stay in its
//! tables, unused.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Local build, updates off", ["Lokalna kompilacja, aktualizacje wyłączone", "本地构建，更新已关闭", "ローカルビルド、更新はオフ", "Lokaler Build, Updates aus", "Compilación local, actualizaciones desactivadas", "Локальна збірка, оновлення вимкнено"]),
    ("{rate} (lower is better)", ["{rate} (im niżej, tym lepiej)", "{rate}（越低越好）", "{rate}（低いほど良い）", "{rate} (niedriger ist besser)", "{rate} (cuanto menor, mejor)", "{rate} (що менше, то краще)"]),
    ("Full screen. Click to record", ["Cały ekran. Kliknij, aby nagrać", "全屏。点按以录制", "全画面。クリックで収録", "Ganzer Bildschirm. Klicken zum Aufzeichnen", "Pantalla completa. Haz clic para grabar", "Увесь екран. Клацніть, щоб записати"]),
    ("Full screen. Click to capture", ["Cały ekran. Kliknij, aby uchwycić", "全屏。点按以截图", "全画面。クリックで撮影", "Ganzer Bildschirm. Klicken zum Aufnehmen", "Pantalla completa. Haz clic para capturar", "Увесь екран. Клацніть, щоб зняти"]),
    ("Ready anywhere. Hold {} to dictate", ["Gotowy wszędzie. Przytrzymaj {}, aby dyktować", "随处可用。按住 {} 进行听写", "どこでも使えます。{} を押している間に音声入力", "Überall bereit. {} halten zum Diktieren", "Listo en cualquier lugar. Mantén {} para dictar", "Готово всюди. Утримуйте {}, щоб диктувати"]),
    ("Ready anywhere. Press {} to start and stop dictating", ["Gotowy wszędzie. Naciśnij {}, aby zacząć i zakończyć dyktowanie", "随处可用。按 {} 开始和停止听写", "どこでも使えます。{} を押して音声入力を開始・停止", "Überall bereit. {} drücken zum Starten und Beenden des Diktats", "Listo en cualquier lugar. Pulsa {} para empezar y terminar de dictar", "Готово всюди. Натисніть {}, щоб почати й завершити диктування"]),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", ["Gotowe wszędzie. Dyktuj skrótami pulpitu", "随处可用。使用桌面快捷键听写", "どこでも利用可能。デスクトップのショートカットで音声入力", "Überall bereit. Diktiere mit den Tastenkürzeln des Desktops", "Listo en cualquier lugar. Dicta con los atajos del escritorio", "Готово всюди. Диктуйте за допомогою системних комбінацій клавіш"]),
    ("Loading model ({}s)", ["Wczytywanie modelu ({} s)", "正在加载模型（{} 秒）", "モデルを読み込み中（{} 秒）", "Modell wird geladen ({} s)", "Cargando modelo ({} s)", "Завантаження моделі в памʼять ({} с)"]),
    ("Ready: {}", ["Gotowe: {}", "已就绪：{}", "完了：{}", "Fertig: {}", "Lista: {}", "Готово: {}"]),
    ("Dictations: {count}", ["Dyktowania: {count}", "听写：{count}", "音声入力: {count}", "Diktate: {count}", "Dictados: {count}", "Диктувань: {count}"]),
    ("Words: {words}", ["Słowa: {words}", "字词：{words}", "単語: {words}", "Wörter: {words}", "Palabras: {words}", "Слів: {words}"]),
    ("Words per minute: {wpm}", ["Słowa na minutę: {wpm}", "每分钟字词：{wpm}", "毎分の単語数: {wpm}", "Wörter pro Minute: {wpm}", "Palabras por minuto: {wpm}", "Слів за хвилину: {wpm}"]),
    ("Changed by Output: {percent}%", ["Zmienione przez Wyjście: {percent}%", "被输出更改：{percent}%", "出力による変更: {percent}%", "Von der Ausgabe geändert: {percent} %", "Cambiados por Salida: {percent} %", "Змінено Виведенням: {percent}%"]),
    ("Daily streak: {days}", ["Seria dni: {days}", "连续天数：{days}", "連続日数: {days}", "Tage in Folge: {days}", "Días seguidos: {days}", "Днів поспіль: {days}"]),
    ("{audio} ms audio", ["{audio} ms dźwięku", "音频 {audio} 毫秒", "音声 {audio} ms", "{audio} ms Audio", "{audio} ms de audio", "{audio} мс аудіо"]),
    ("{inference} ms inference", ["{inference} ms wnioskowania", "推理 {inference} 毫秒", "推論 {inference} ms", "{inference} ms Inferenz", "{inference} ms de inferencia", "{inference} мс обробки"]),
    ("Language: {language}", ["Język: {language}", "语言：{language}", "言語: {language}", "Sprache: {language}", "Idioma: {language}", "Мова: {language}"]),
    ("VibeHex records automatically", ["VibeHex nagra automatycznie", "VibeHex 会自动录制", "VibeHex が自動で録音します", "VibeHex nimmt automatisch auf", "VibeHex grabará automáticamente", "VibeHex записує автоматично"]),
    ("Recording: {title} ({elapsed})", ["Nagrywanie: {title} ({elapsed})", "录音中：{title}（{elapsed}）", "録音中: {title}（{elapsed}）", "Aufnahme: {title} ({elapsed})", "Grabando: {title} ({elapsed})", "Запис: {title} ({elapsed})"]),
    ("Recording: {title} ({elapsed}), microphone is silent", ["Nagrywanie: {title} ({elapsed}), mikrofon milczy", "录音中：{title}（{elapsed}），麦克风没有声音", "録音中: {title}（{elapsed}）、マイクが無音です", "Aufnahme: {title} ({elapsed}), Mikrofon ist stumm", "Grabando: {title} ({elapsed}), el micrófono está en silencio", "Запис: {title} ({elapsed}), мікрофон мовчить"]),
    ("Now: {}", ["Teraz: {}", "现在：{}", "進行中: {}", "Jetzt: {}", "Ahora: {}", "Зараз: {}"]),
    ("median {median} s, slowest {slowest} s", ["mediana {median} s, najwolniej {slowest} s", "中位数 {median} 秒，最慢 {slowest} 秒", "中央値 {median} 秒、最遅 {slowest} 秒", "Median {median} s, langsamster {slowest} s", "mediana {median} s, más lento {slowest} s", "медіана {median} с, найповільніше {slowest} с"]),
    ("Recording: {title} ({elapsed}), microphone muted", ["Nagrywanie: {title} ({elapsed}), mikrofon wyciszony", "录音中：{title}（{elapsed}），麦克风已静音", "録音中: {title}（{elapsed}）、マイクはミュート中", "Aufnahme: {title} ({elapsed}), Mikrofon stummgeschaltet", "Grabando: {title} ({elapsed}), micrófono silenciado", "Запис: {title} ({elapsed}), мікрофон вимкнено"]),
    ("Recording screen ({})", ["Nagrywanie ekranu ({})", "正在录制屏幕（{}）", "画面を収録中（{}）", "Bildschirmaufnahme ({})", "Grabando pantalla ({})", "Запис екрана ({})"]),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", ["Tych fragmentów nie udało się przepisać i brakuje ich w tekście: {parts}. {reason}", "这些部分无法转写，文本中没有它们：{parts}。{reason}", "次の部分は文字起こしできず、テキストに含まれていません: {parts}。{reason}", "Diese Teile konnten nicht transkribiert werden und fehlen im Text: {parts}. {reason}", "Estas partes no se pudieron transcribir y faltan en el texto: {parts}. {reason}", "Ці частини не вдалося розшифрувати, і їх немає в тексті: {parts}. {reason}"]),
    ("Drag a new area, Esc to restore", ["Przeciągnij nowy obszar, Esc, aby przywrócić", "拖动新区域，按 Esc 恢复", "新しい範囲をドラッグ、Esc で復元", "Neuen Bereich ziehen, Esc zum Wiederherstellen", "Arrastra un área nueva, Esc para restaurar", "Перетягніть нову область, Esc для відновлення"]),
    ("Edit the size above, drag to reposition", ["Zmień rozmiar powyżej, przeciągnij, aby zmienić położenie", "在上方编辑尺寸，拖动以调整位置", "上のサイズを編集、ドラッグして位置を調整", "Größe oben bearbeiten, durch Ziehen verschieben", "Edita el tamaño arriba, arrastra para reposicionar", "Змініть розмір вище, перетягніть, щоб перемістити"]),
    ("Dismiss, kept in {}", ["Zamknij, zapisane w {}", "关闭，已保存在 {}", "閉じる、{} に保存済み", "Schließen, in {} aufbewahrt", "Cerrar, guardado en {}", "Закрити, збережено в {}"]),
    ("Dismiss, not saved", ["Zamknij, niezapisane", "关闭，未保存", "閉じる、未保存", "Schließen, nicht gespeichert", "Cerrar, no guardado", "Закрити, не збережено"]),
    ("Saved in {}, also in History", ["Zapisane w {}, także w historii", "已保存在 {}，历史记录中也有", "{} に保存しました、履歴にもあります", "In {} gespeichert, auch im Verlauf", "Guardado en {}, también en el historial", "Збережено в {}, також в історії"]),
    ("Ready, 1 agent", ["Gotowe, 1 agent", "就绪，1 个助手", "準備完了、1 件のエージェント", "Bereit, 1 Agent", "Listo, 1 agente", "Готово, 1 агент"]),
    ("Ready, {} agents", ["Gotowe, agenci: {}", "就绪，{} 个助手", "準備完了、{} 件のエージェント", "Bereit, {} Agenten", "Listo, {} agentes", "Готово, агентів: {}"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Local build, updates off", "Build local, mises à jour désactivées"),
    ("{rate} (lower is better)", "{rate} (plus bas, c'est mieux)"),
    ("Full screen. Click to record", "Plein écran. Cliquez pour enregistrer"),
    ("Full screen. Click to capture", "Plein écran. Cliquez pour capturer"),
    ("Ready anywhere. Hold {} to dictate", "Prêt partout. Maintenez {} pour dicter"),
    ("Ready anywhere. Press {} to start and stop dictating", "Prêt partout. Appuyez sur {} pour commencer et arrêter la dictée"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Prêt partout. Utilisez les raccourcis de votre bureau pour dicter"),
    ("Loading model ({}s)", "Chargement du modèle ({} s)"),
    ("Ready: {}", "Prête : {}"),
    ("Dictations: {count}", "Dictées : {count}"),
    ("Words: {words}", "Mots : {words}"),
    ("Words per minute: {wpm}", "Mots par minute : {wpm}"),
    ("Changed by Output: {percent}%", "Modifiées par Sortie : {percent} %"),
    ("Daily streak: {days}", "Jours d'affilée : {days}"),
    ("{audio} ms audio", "{audio} ms d'audio"),
    ("{inference} ms inference", "{inference} ms d'inférence"),
    ("Language: {language}", "Langue : {language}"),
    ("VibeHex records automatically", "VibeHex enregistre automatiquement"),
    ("Recording: {title} ({elapsed})", "Enregistrement : {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Enregistrement : {title} ({elapsed}), le micro est muet"),
    ("Now: {}", "Maintenant : {}"),
    ("median {median} s, slowest {slowest} s", "médiane {median} s, plus lent {slowest} s"),
    ("Recording: {title} ({elapsed}), microphone muted", "Enregistrement : {title} ({elapsed}), micro coupé"),
    ("Recording screen ({})", "Enregistrement de l'écran ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Ces passages n'ont pas pu être transcrits et manquent dans le texte : {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Faites glisser une nouvelle zone, Esc pour restaurer"),
    ("Edit the size above, drag to reposition", "Modifiez la taille ci-dessus, faites glisser pour repositionner"),
    ("Dismiss, kept in {}", "Fermer, conservée dans {}"),
    ("Dismiss, not saved", "Fermer, non enregistrée"),
    ("Saved in {}, also in History", "Enregistrée dans {}, aussi dans l’historique"),
    ("Ready, 1 agent", "Prêt, 1 agent"),
    ("Ready, {} agents", "Prêt, {} agents"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Local build, updates off", "Build local, atualizações desativadas"),
    ("{rate} (lower is better)", "{rate} (quanto menor, melhor)"),
    ("Full screen. Click to record", "Tela inteira. Clique para gravar"),
    ("Full screen. Click to capture", "Tela inteira. Clique para capturar"),
    ("Ready anywhere. Hold {} to dictate", "Pronto em qualquer lugar. Segure {} para ditar"),
    ("Ready anywhere. Press {} to start and stop dictating", "Pronto em qualquer lugar. Pressione {} para começar e parar de ditar"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Pronto em qualquer lugar. Use os atalhos do ambiente de trabalho para ditar"),
    ("Loading model ({}s)", "Carregando modelo ({} s)"),
    ("Ready: {}", "Pronta: {}"),
    ("Dictations: {count}", "Ditados: {count}"),
    ("Words: {words}", "Palavras: {words}"),
    ("Words per minute: {wpm}", "Palavras por minuto: {wpm}"),
    ("Changed by Output: {percent}%", "Alterados pela Saída: {percent}%"),
    ("Daily streak: {days}", "Dias seguidos: {days}"),
    ("{audio} ms audio", "{audio} ms de áudio"),
    ("{inference} ms inference", "{inference} ms de inferência"),
    ("Language: {language}", "Idioma: {language}"),
    ("VibeHex records automatically", "O VibeHex grava automaticamente"),
    ("Recording: {title} ({elapsed})", "Gravando: {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Gravando: {title} ({elapsed}), o microfone está sem som"),
    ("Now: {}", "Agora: {}"),
    ("median {median} s, slowest {slowest} s", "mediana {median} s, mais lento {slowest} s"),
    ("Recording: {title} ({elapsed}), microphone muted", "Gravando: {title} ({elapsed}), microfone silenciado"),
    ("Recording screen ({})", "Gravando tela ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Estas partes não puderam ser transcritas e faltam no texto: {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Arraste uma nova área, Esc para restaurar"),
    ("Edit the size above, drag to reposition", "Edite o tamanho acima, arraste para reposicionar"),
    ("Dismiss, kept in {}", "Fechar, guardada em {}"),
    ("Dismiss, not saved", "Fechar, não salva"),
    ("Saved in {}, also in History", "Salva em {}, também no histórico"),
    ("Ready, 1 agent", "Pronto, 1 agente"),
    ("Ready, {} agents", "Pronto, {} agentes"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Local build, updates off", "Локальная сборка, обновления выключены"),
    ("{rate} (lower is better)", "{rate} (чем меньше, тем лучше)"),
    ("Full screen. Click to record", "Весь экран. Нажмите, чтобы записать"),
    ("Full screen. Click to capture", "Весь экран. Нажмите, чтобы снять"),
    ("Ready anywhere. Hold {} to dictate", "Готово везде. Удерживайте {}, чтобы диктовать"),
    ("Ready anywhere. Press {} to start and stop dictating", "Готово везде. Нажмите {}, чтобы начать и закончить диктовку"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Готово везде. Диктуйте с помощью сочетаний клавиш окружения"),
    ("Loading model ({}s)", "Загрузка модели в память ({} с)"),
    ("Ready: {}", "Готово: {}"),
    ("Dictations: {count}", "Диктовок: {count}"),
    ("Words: {words}", "Слов: {words}"),
    ("Words per minute: {wpm}", "Слов в минуту: {wpm}"),
    ("Changed by Output: {percent}%", "Изменено Выводом: {percent}%"),
    ("Daily streak: {days}", "Дней подряд: {days}"),
    ("{audio} ms audio", "{audio} мс звука"),
    ("{inference} ms inference", "{inference} мс обработки"),
    ("Language: {language}", "Язык: {language}"),
    ("VibeHex records automatically", "VibeHex записывает автоматически"),
    ("Recording: {title} ({elapsed})", "Запись: {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Запись: {title} ({elapsed}), микрофон молчит"),
    ("Now: {}", "Сейчас: {}"),
    ("median {median} s, slowest {slowest} s", "медиана {median} с, медленнее всего {slowest} с"),
    ("Recording: {title} ({elapsed}), microphone muted", "Запись: {title} ({elapsed}), микрофон выключен"),
    ("Recording screen ({})", "Запись экрана ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Эти фрагменты не удалось расшифровать, в тексте их нет: {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Перетащите новую область, Esc для восстановления"),
    ("Edit the size above, drag to reposition", "Измените размер выше, перетащите, чтобы переместить"),
    ("Dismiss, kept in {}", "Закрыть, сохранено в {}"),
    ("Dismiss, not saved", "Закрыть, не сохранено"),
    ("Saved in {}, also in History", "Сохранено в {}, также в истории"),
    ("Ready, 1 agent", "Готово, 1 агент"),
    ("Ready, {} agents", "Готово, агентов: {}"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Local build, updates off", "Helyi build, frissítések kikapcsolva"),
    ("Full screen. Click to record", "Teljes képernyő. Kattintson a felvételhez"),
    ("Full screen. Click to capture", "Teljes képernyő. Kattintson a rögzítéshez"),
    ("Ready anywhere. Hold {} to dictate", "Bárhol kész. Diktáláshoz tartsa nyomva: {}"),
    ("Ready anywhere. Press {} to start and stop dictating", "Bárhol kész. A diktálás indításához és leállításához nyomja meg: {}"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Bárhol kész. Diktáljon az asztali környezet billentyűparancsaival"),
    ("Now: {}", "Most: {}"),
    ("median {median} s, slowest {slowest} s", "medián {median} s, leglassabb {slowest} s"),
    ("{rate} (lower is better)", "{rate} (a kisebb a jobb)"),
    ("Loading model ({}s)", "Modell betöltése ({} mp)"),
    ("Ready: {}", "Kész: {}"),
    ("Dictations: {count}", "Diktálások: {count}"),
    ("Words: {words}", "Szavak: {words}"),
    ("Words per minute: {wpm}", "Szó percenként: {wpm}"),
    ("Changed by Output: {percent}%", "A Kimenet módosította: {percent}%"),
    ("Daily streak: {days}", "Napi sorozat: {days}"),
    ("{audio} ms audio", "{audio} ms hang"),
    ("{inference} ms inference", "{inference} ms feldolgozás"),
    ("Language: {language}", "Nyelv: {language}"),
    ("VibeHex records automatically", "A VibeHex automatikusan rögzít"),
    ("Recording: {title} ({elapsed})", "Felvétel: {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Felvétel: {title} ({elapsed}), a mikrofon néma"),
    ("Recording: {title} ({elapsed}), microphone muted", "Felvétel: {title} ({elapsed}), mikrofon némítva"),
    ("Recording screen ({})", "Képernyőfelvétel ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Ezeket a részeket nem sikerült leiratozni, és hiányoznak a szövegből: {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Húzzon új területet, Esc a visszaállításhoz"),
    ("Edit the size above, drag to reposition", "Szerkessze a méretet fent, húzza az áthelyezéshez"),
    ("Dismiss, kept in {}", "Bezárás, {} mappában megőrizve"),
    ("Dismiss, not saved", "Bezárás, nincs mentve"),
    ("Saved in {}, also in History", "Mentve: {}, az előzményekben is"),
    ("Ready, 1 agent", "Kész, 1 ügynök"),
    ("Ready, {} agents", "Kész, {} ügynök"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Local build, updates off", "Yerel derleme, güncellemeler kapalı"),
    ("Full screen. Click to record", "Tam ekran. Kaydetmek için tıklayın"),
    ("Full screen. Click to capture", "Tam ekran. Yakalamak için tıklayın"),
    ("Ready anywhere. Hold {} to dictate", "Her yerde hazır. Dikte için {} tuşunu basılı tutun"),
    ("Ready anywhere. Press {} to start and stop dictating", "Her yerde hazır. Dikteyi başlatıp durdurmak için {} tuşuna basın"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Her yerde hazır. Dikte için masaüstünüzün kısayollarını kullanın"),
    ("Now: {}", "Şimdi: {}"),
    ("median {median} s, slowest {slowest} s", "ortanca {median} sn, en yavaş {slowest} sn"),
    ("{rate} (lower is better)", "{rate} (düşük olan daha iyi)"),
    ("Loading model ({}s)", "Model yükleniyor ({} sn)"),
    ("Ready: {}", "Hazır: {}"),
    ("Dictations: {count}", "Dikteler: {count}"),
    ("Words: {words}", "Kelimeler: {words}"),
    ("Words per minute: {wpm}", "Dakikadaki kelime: {wpm}"),
    ("Changed by Output: {percent}%", "Çıktının değiştirdiği: %{percent}"),
    ("Daily streak: {days}", "Günlük seri: {days}"),
    ("{audio} ms audio", "{audio} ms ses"),
    ("{inference} ms inference", "{inference} ms çıkarım"),
    ("Language: {language}", "Dil: {language}"),
    ("VibeHex records automatically", "VibeHex otomatik olarak kaydeder"),
    ("Recording: {title} ({elapsed})", "Kaydediliyor: {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Kaydediliyor: {title} ({elapsed}), mikrofon sessiz"),
    ("Recording: {title} ({elapsed}), microphone muted", "Kaydediliyor: {title} ({elapsed}), mikrofon kapalı"),
    ("Recording screen ({})", "Ekran kaydediliyor ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Bu bölümler yazıya dökülemedi ve metinde eksik: {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Yeni bir alan sürükleyin, Esc ile geri yükleyin"),
    ("Edit the size above, drag to reposition", "Yukarıdan boyutu düzenleyin, taşımak için sürükleyin"),
    ("Dismiss, kept in {}", "Kapat, {} içinde saklandı"),
    ("Dismiss, not saved", "Kapat, kaydedilmedi"),
    ("Saved in {}, also in History", "{} içine kaydedildi, geçmişte de var"),
    ("Ready, 1 agent", "Hazır, 1 ajan"),
    ("Ready, {} agents", "Hazır, {} ajan"),
];

#[rustfmt::skip]
pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("Recording screen ({})", "Registrazione schermo ({})"),
    ("These parts couldn't be transcribed and are missing from the text: {parts}. {reason}", "Queste parti non sono state trascritte e mancano nel testo: {parts}. {reason}"),
    ("Drag a new area, Esc to restore", "Trascina una nuova area, Esc per ripristinare"),
    ("Edit the size above, drag to reposition", "Modifica la dimensione sopra, trascina per riposizionare"),
    ("Dismiss, kept in {}", "Chiudi, conservato in {}"),
    ("Dismiss, not saved", "Chiudi, non salvato"),
    ("Saved in {}, also in History", "Salvato in {}, anche nella cronologia"),
    ("Ready, 1 agent", "Pronto, 1 agente"),
    ("Ready, {} agents", "Pronto, {} agenti"),
    ("Local build, updates off", "Build locale, aggiornamenti disattivati"),
    ("Full screen. Click to record", "Schermo intero. Fai clic per registrare"),
    ("Full screen. Click to capture", "Schermo intero. Fai clic per acquisire"),
    ("Ready anywhere. Hold {} to dictate", "Pronto ovunque. Tieni premuto {} per dettare"),
    ("Ready anywhere. Press {} to start and stop dictating", "Pronto ovunque. Premi {} per avviare e fermare la dettatura"),
    ("Ready anywhere. Use your desktop's shortcuts to dictate", "Pronto ovunque. Usa le scorciatoie del desktop per dettare"),
    ("Now: {}", "Ora: {}"),
    ("median {median} s, slowest {slowest} s", "mediana {median} s, più lenta {slowest} s"),
    ("{rate} (lower is better)", "{rate} (più basso è meglio)"),
    ("Loading model ({}s)", "Caricamento modello ({} s)"),
    ("Ready: {}", "Pronta: {}"),
    ("Dictations: {count}", "Dettature: {count}"),
    ("Words: {words}", "Parole: {words}"),
    ("Words per minute: {wpm}", "Parole al minuto: {wpm}"),
    ("Changed by Output: {percent}%", "Modificate da Output: {percent}%"),
    ("Daily streak: {days}", "Giorni consecutivi: {days}"),
    ("{audio} ms audio", "{audio} ms audio"),
    ("{inference} ms inference", "{inference} ms inferenza"),
    ("Language: {language}", "Lingua: {language}"),
    ("VibeHex records automatically", "VibeHex registra automaticamente"),
    ("Recording: {title} ({elapsed})", "Registrazione: {title} ({elapsed})"),
    ("Recording: {title} ({elapsed}), microphone is silent", "Registrazione: {title} ({elapsed}), il microfono non riceve suono"),
    ("Recording: {title} ({elapsed}), microphone muted", "Registrazione: {title} ({elapsed}), microfono silenziato"),
];

#[cfg(test)]
mod tests {
    use super::super::naming::tests::{sources, translated_literals};

    /// A middle dot between two words.
    const JOIN: &str = " · ";

    /// Sources that may write one: it is another format's, or a developer's
    /// tool, not the interface's.
    const KEPT_SOURCES: &[&str] = &[
        // The `hex` command's output, and meeting Markdown and reports.
        "src/control/",
        "src/control.rs",
        "src/meeting/",
        "src/meeting.rs",
        // The Playground's story names and tuning labels.
        "src/rune_ui/playground.rs",
        "src/rune_ui/story_link.rs",
        "src/rune_ui/hud_stories.rs",
        "src/rune_ui/onboarding_kit/stories.rs",
        "src/rune_ui/onboarding_kit/stories/",
        "src/rune_ui/capture_capsule/playground.rs",
        "src/rune_ui/capture_capsule/playground/",
        "src/rune_ui/capture_capsule/tuning.rs",
        // A capture summary's `[hex-annotate … · locator]` header: the
        // format agents read back, not the window's words.
        "src/capture_host/annotate_read.rs",
        "src/capture_host/paste_source.rs",
    ];

    /// A speaker's line in a transcript's Markdown (`**You** · 00:01`): the
    /// file's format, which Copy transcript writes too.
    const TRANSCRIPT_LINE: &str = "** · ";

    #[test]
    fn no_translated_string_joins_words_with_a_middle_dot() {
        let six: std::collections::HashMap<_, _> =
            super::super::super::all_translations().copied().collect();
        let others = [
            super::super::super::french::table(),
            super::super::super::portuguese::table(),
            super::super::super::russian::table(),
        ];
        let mut checked = 0;
        for (path, source) in sources() {
            for literal in translated_literals(&source) {
                let english = literal.as_str();
                let translated = six.get(english).into_iter().flatten().copied();
                let translated = translated.chain(
                    others
                        .iter()
                        .filter_map(|table| table.get(english).copied()),
                );
                for text in std::iter::once(english).chain(translated) {
                    assert!(
                        !text.contains(JOIN),
                        "{} shows {text:?}: set the parts apart instead (rune_ui::lists::apart), \
                         or join them with a comma or brackets",
                        path.display()
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 1000, "only {checked} translated strings found");
    }

    /// The same for a line built with `format!` or `join`.
    #[test]
    fn no_interface_source_writes_a_middle_dot_between_words() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (path, source) in sources() {
            let name = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if KEPT_SOURCES.iter().any(|kept| name.starts_with(kept)) {
                continue;
            }
            for line in source.lines() {
                assert!(
                    !line.replace(TRANSCRIPT_LINE, "").contains(JOIN),
                    "{name} joins words with a middle dot: {}",
                    line.trim()
                );
            }
        }
    }
}
