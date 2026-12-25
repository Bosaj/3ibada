//! Español, Deutsch, Nederlands, Türkçe, Bahasa Indonesia. Lookup tables; a missing
//! key falls back to English in `i18n::t`.
use crate::events::Ev;
use crate::i18n::K::{self, *};
use crate::model::{Lang, Prayer};

type Table = &'static [(K, &'static str)];

static ES: Table = &[
    (AdhanMecca, "Adhan · Masjid al-Haram, La Meca"), (AdhanMedina, "Adhan · Mezquita del Profeta, Medina"), (AdhanShalkar, "Adhan · Shalkar, Kazajistán"), (AdhanHistoric, "Adhan · Hiyaz, finales del siglo XIX, cilindro de cera"), (AdhanAzeez, "Adhan · Aaqib Azeez"), (AdhanAndrewler, "Adhan · grabado por Andrewler"), (AdhanFajrMalmo, "Adhan del Fajr · Mezquita de Malmö, Suecia"), (FajrSound, "Adhan del Fajr"), (SameAsOthers, "Igual que las demás oraciones"),
    (Position, "Posición"), (PlaceAuto, "Auto"), (PlaceClock, "Junto al reloj"), (PlaceStart, "Junto a Inicio"), (Shows, "Muestra"), (PartLogo, "Logo"), (PartPrayer, "Oración"), (PartTime, "Hora"), (PartCountdown, "Cuenta atrás"), (PartBar, "Progreso"), (PartDate, "Fecha"), (PartNext, "Próxima"), (PartTimes, "Horarios"), (Size, "Tamaño"), (Small, "Pequeño"), (Medium, "Mediano"), (Large, "Grande"),
    (Hadith, "Hadiz"), (HadithOfDay, "Hadiz del día"), (Nawawi, "Los cuarenta hadices de an-Nawawi"), (InEnglish, "Traducción al inglés"), (AdhanCasablanca, "Adhan · Mezquita Hassan II, Casablanca"), (AdhanFakhri, "Adhan · Sabah Fakhri"), (AdhanCalm, "Adhan · voz serena"), (QuranFatiha, "Corán · Al-Fatiha · Mishary Alafasy"), (Downloading, "Descargando…"), (Stop, "Detener"), (DownloadOnce, "Se descarga una vez y luego funciona sin conexión"), (OnThisPc, "En este PC"), (BuiltIn, "Integrado, sin descarga"),
    (Practice, "Práctica"), (Tasbih, "Tasbih"), (FreeCount, "Libre"), (Reset, "Reiniciar"), (PrayerLog, "Registro de oraciones"), (StreakDays, "días seguidos"), (PrayedToday, "hoy"), (TasbihHint, "Haz clic en el anillo o pulsa Espacio"), (MarkHint, "Haz clic en una oración en Hoy, o en un punto aquí, para marcarla"), (Done, "Completado"),
    (Next, "Próxima oración"), (Remaining, "Queda"), (Today, "Hoy"), (Month, "Mes"), (Qibla, "Qibla"), (Place, "Lugar"),
    (Settings, "Ajustes"), (OpenStudio, "Abrir 3ibada"), (Quit, "Salir"), (Close, "Cerrar"),
    (SrcHabous, "Ministerio de Habices · oficial"), (SrcAlAdhan, "AlAdhan · mundial"), (SrcOffline, "Cálculo astronómico sin conexión"),
    (Syncing, "Sincronizando…"), (Language, "Idioma"), (Theme, "Tema"), (ThemeSystem, "Sistema"), (ThemeLight, "Claro"), (ThemeDark, "Oscuro"),
    (Hour24, "Reloj de 24 horas"), (Pill, "Barra de tareas"), (PillShift, "Distancia a la bandeja"), (Widget, "Widget de escritorio"),
    (WidgetLock, "Bloquear posición"), (WidgetOpacity, "Opacidad"), (Autostart, "Iniciar con Windows"), (StartMenuShortcut, "Acceso directo en el menú Inicio"), (DesktopShortcut, "Acceso directo en el escritorio"), (ShortcutOffer, "¿Añadir 3ibada al menú Inicio y al escritorio?"), (AddShortcuts, "Añadir"), (NotNow, "Ahora no"), (Sound, "Sonido del adhan"),
    (SoundMelodic, "Melodía Hijaz"), (SoundChime, "Campanilla"), (SoundCustom, "Archivo propio"), (SoundSilent, "Silencio"),
    (Test, "Probar"), (Choose, "Elegir archivo"), (Reminder, "Aviso antes de la oración (min)"), (Alerts, "Aviso por oración"),
    (SearchHint, "Busca entre 190 ciudades marroquíes"), (SearchOnline, "Buscar en el mundo"), (Method, "Método de cálculo"),
    (AsrSchool, "Escuela para el Asr"), (AsrMaliki, "Malikí"), (AsrShafii, "Shafií"), (AsrHanbali, "Hanbalí"), (AsrNote, "Malikí, shafií, hanbalí: el Asr empieza cuando la sombra iguala al objeto. Hanafí: cuando mide el doble, así que más tarde."), (AsrHanafi, "Hanafí"), (Offsets, "Ajuste en minutos"),
    (Export, "Exportar CSV"), (Bearing, "Rumbo"), (Distance, "Distancia"), (Exported, "Guardado en"), (NoResults, "Sin resultados"),
    (Official, "Ciudades oficiales"), (Worldwide, "En el mundo"), (Hide, "Ocultar"), (TimeFor, "Es la hora de"), (In, "en"),
    (MinShort, "min"), (Off, "No"), (On, "Sí"), (Display, "Pantalla"), (Startup, "Inicio"), (Notifications, "Avisos"),
    (Location, "Ubicación"), (Eco, "Modo de bajo consumo activo"), (Previous, "Anterior"), (NextMonth, "Siguiente"), (Sunrise, "Salida del sol"),
    (FileNone, "Ningún archivo"), (SearchPlaceholder, "Buscar una ciudad…"), (LockScreen, "Pantalla de bloqueo"),
    (LockSync, "Actualizar la tarjeta en cada oración"), (LockApply, "Aplicar ahora"), (LockRestore, "Restaurar original"),
    (LockRight, "Derecha"), (LockLeft, "Izquierda"), (LockNote, "La tarjeta va a media altura, a un lado, sin tapar el widget de Windows 11 ni los iconos de estado."),
    (LockDone, "Pantalla de bloqueo actualizada"), (LockFailed, "No se pudo cambiar la pantalla de bloqueo"), (LockRestored, "Imagen original restaurada"),
    (Imsak, "Imsak"), (Iftar, "Iftar"), (Suhoor, "Suhur"), (Ramadan, "Ramadán"), (RamadanDay, "día"), (Jumua, "Yumu'a"),
    (JumuaSub, "en 45 min · hora de prepararse"), (Kahf, "Sura al-Kahf"), (KahfSub, "Sunna del viernes"),
    (MorningAdhkar, "Adhkar de la mañana"), (EveningAdhkar, "Adhkar de la tarde"), (AdhkarSub, "Unos minutos de recuerdo"),
    (Tomorrow, "Mañana"), (NextEvent, "Próximo evento"), (Days, "días"), (Reminders, "Recordatorios"),
    (RamadanMode, "Modo Ramadán (suhur, imsak, iftar)"), (ImsakMin, "Imsak antes del Fajr (min)"), (SuhoorMin, "Aviso de suhur antes del Fajr (min)"),
    (FridayRem, "Viernes: al-Kahf y Yumu'a"), (AdhkarRem, "Adhkar de mañana y tarde"), (EventRem, "Avisarme la víspera de los eventos"),
    (Hotkey, "Win+Alt+P abre el panel"), (Hijri, "Hégira"), (Event, "Evento"), (Today2, "hoy"), (CardSide, "Posición de la tarjeta"),
    (Appearance, "Fuentes e imágenes"), (ArabicFont, "Fuente árabe"), (LatinFont, "Fuente latina"), (LoadFont, "Cargar un archivo de fuente"), (Picture, "Imagen de cabecera"), (NoPicture, "Ninguna (zellige)"), (DailyPicture, "Imagen del día"), (PicLock, "Usar la imagen en la pantalla de bloqueo"), (DefaultFont, "Predeterminada"),
];

static DE: Table = &[
    (AdhanMecca, "Adhan · Masjid al-Haram, Mekka"), (AdhanMedina, "Adhan · Prophetenmoschee, Medina"), (AdhanShalkar, "Adhan · Schalkar, Kasachstan"), (AdhanHistoric, "Adhan · Hedschas, spätes 19. Jh., Wachswalze"), (AdhanAzeez, "Adhan · Aaqib Azeez"), (AdhanAndrewler, "Adhan · aufgenommen von Andrewler"), (AdhanFajrMalmo, "Fadschr-Adhan · Moschee Malmö, Schweden"), (FajrSound, "Fadschr-Adhan"), (SameAsOthers, "Wie bei den anderen Gebeten"),
    (Position, "Position"), (PlaceAuto, "Auto"), (PlaceClock, "An der Uhr"), (PlaceStart, "Am Start"), (Shows, "Zeigt"), (PartLogo, "Logo"), (PartPrayer, "Gebet"), (PartTime, "Uhrzeit"), (PartCountdown, "Countdown"), (PartBar, "Fortschritt"), (PartDate, "Datum"), (PartNext, "Nächstes"), (PartTimes, "Zeiten"), (Size, "Größe"), (Small, "Klein"), (Medium, "Mittel"), (Large, "Groß"),
    (Hadith, "Hadith"), (HadithOfDay, "Hadith des Tages"), (Nawawi, "Die vierzig Hadithe von an-Nawawi"), (InEnglish, "Englische Übersetzung"), (AdhanCasablanca, "Adhan · Hassan-II.-Moschee, Casablanca"), (AdhanFakhri, "Adhan · Sabah Fakhri"), (AdhanCalm, "Adhan · ruhige Stimme"), (QuranFatiha, "Koran · Al-Fatiha · Mishary Alafasy"), (Downloading, "Wird geladen…"), (Stop, "Stopp"), (DownloadOnce, "Einmal geladen, danach offline"), (OnThisPc, "Auf diesem PC"), (BuiltIn, "Eingebaut, kein Download"),
    (Practice, "Andacht"), (Tasbih, "Tasbih"), (FreeCount, "Frei"), (Reset, "Zurücksetzen"), (PrayerLog, "Gebetsprotokoll"), (StreakDays, "Tage in Folge"), (PrayedToday, "heute gebetet"), (TasbihHint, "Ring anklicken oder Leertaste drücken"), (MarkHint, "Klicke auf ein Gebet unter Heute oder auf einen Punkt hier, um es abzuhaken"), (Done, "Fertig"),
    (Next, "Nächstes Gebet"), (Remaining, "Verbleibend"), (Today, "Heute"), (Month, "Monat"), (Qibla, "Qibla"), (Place, "Ort"),
    (Settings, "Einstellungen"), (OpenStudio, "3ibada öffnen"), (Quit, "Beenden"), (Close, "Schließen"),
    (SrcHabous, "Habous-Ministerium · offiziell"), (SrcAlAdhan, "AlAdhan · weltweit"), (SrcOffline, "Astronomische Berechnung offline"),
    (Syncing, "Synchronisiere…"), (Language, "Sprache"), (Theme, "Design"), (ThemeSystem, "System"), (ThemeLight, "Hell"), (ThemeDark, "Dunkel"),
    (Hour24, "24-Stunden-Uhr"), (Pill, "Taskleiste"), (PillShift, "Abstand zum Infobereich"), (Widget, "Desktop-Widget"),
    (WidgetLock, "Position sperren"), (WidgetOpacity, "Deckkraft"), (Autostart, "Mit Windows starten"), (StartMenuShortcut, "Verknüpfung im Startmenü"), (DesktopShortcut, "Verknüpfung auf dem Desktop"), (ShortcutOffer, "3ibada zum Startmenü und Desktop hinzufügen?"), (AddShortcuts, "Hinzufügen"), (NotNow, "Nicht jetzt"), (Sound, "Adhan-Ton"),
    (SoundMelodic, "Hijaz-Melodie"), (SoundChime, "Glockenton"), (SoundCustom, "Eigene Datei"), (SoundSilent, "Stumm"),
    (Test, "Testen"), (Choose, "Datei wählen"), (Reminder, "Erinnerung vor dem Gebet (Min.)"), (Alerts, "Hinweis pro Gebet"),
    (SearchHint, "190 marokkanische Städte durchsuchen"), (SearchOnline, "Weltweit suchen"), (Method, "Berechnungsmethode"),
    (AsrSchool, "Rechtsschule für Asr"), (AsrMaliki, "Maliki"), (AsrShafii, "Schafii"), (AsrHanbali, "Hanbali"), (AsrNote, "Maliki, Schafii, Hanbali: Asr beginnt, wenn der Schatten so lang ist wie der Gegenstand. Hanafi: doppelt so lang, also später."), (AsrHanafi, "Hanafi"), (Offsets, "Minutenkorrektur"),
    (Export, "CSV exportieren"), (Bearing, "Richtung"), (Distance, "Entfernung"), (Exported, "Gespeichert unter"), (NoResults, "Keine Treffer"),
    (Official, "Offizielle Städte"), (Worldwide, "Weltweit"), (Hide, "Ausblenden"), (TimeFor, "Es ist Zeit für"), (In, "in"),
    (MinShort, "Min."), (Off, "Aus"), (On, "Ein"), (Display, "Anzeige"), (Startup, "Start"), (Notifications, "Hinweise"),
    (Location, "Standort"), (Eco, "Energiesparmodus aktiv"), (Previous, "Zurück"), (NextMonth, "Weiter"), (Sunrise, "Sonnenaufgang"),
    (FileNone, "Keine Datei gewählt"), (SearchPlaceholder, "Stadt suchen…"), (LockScreen, "Sperrbildschirm"),
    (LockSync, "Karte bei jedem Gebet aktualisieren"), (LockApply, "Jetzt anwenden"), (LockRestore, "Original wiederherstellen"),
    (LockRight, "Rechts"), (LockLeft, "Links"), (LockNote, "Die Karte sitzt seitlich in der Mitte und verdeckt weder das Windows-11-Widget noch die Statussymbole."),
    (LockDone, "Sperrbildschirm aktualisiert"), (LockFailed, "Sperrbildschirm konnte nicht geändert werden"), (LockRestored, "Originalbild wiederhergestellt"),
    (Imsak, "Imsak"), (Iftar, "Iftar"), (Suhoor, "Suhur"), (Ramadan, "Ramadan"), (RamadanDay, "Tag"), (Jumua, "Freitagsgebet"),
    (JumuaSub, "in 45 Min. · Zeit, sich vorzubereiten"), (Kahf, "Sure al-Kahf"), (KahfSub, "Sunna am Freitag"),
    (MorningAdhkar, "Morgen-Adhkar"), (EveningAdhkar, "Abend-Adhkar"), (AdhkarSub, "Ein paar Minuten Gedenken"),
    (Tomorrow, "Morgen"), (NextEvent, "Nächstes Ereignis"), (Days, "Tagen"), (Reminders, "Erinnerungen"),
    (RamadanMode, "Ramadan-Modus (Suhur, Imsak, Iftar)"), (ImsakMin, "Imsak vor Fajr (Min.)"), (SuhoorMin, "Suhur-Erinnerung vor Fajr (Min.)"),
    (FridayRem, "Freitag: al-Kahf und Freitagsgebet"), (AdhkarRem, "Morgen- und Abend-Adhkar"), (EventRem, "Am Vorabend an Ereignisse erinnern"),
    (Hotkey, "Win+Alt+P öffnet das Panel"), (Hijri, "Hidschri"), (Event, "Ereignis"), (Today2, "heute"), (CardSide, "Position der Karte"),
    (Appearance, "Schriften und Bilder"), (ArabicFont, "Arabische Schrift"), (LatinFont, "Lateinische Schrift"), (LoadFont, "Schriftdatei laden"), (Picture, "Kopfbild"), (NoPicture, "Keins (Zellige-Muster)"), (DailyPicture, "Bild des Tages"), (PicLock, "Bild auf dem Sperrbildschirm verwenden"), (DefaultFont, "Standard"),
];

static NL: Table = &[
    (AdhanMecca, "Adhan · Masjid al-Haram, Mekka"), (AdhanMedina, "Adhan · Moskee van de Profeet, Medina"), (AdhanShalkar, "Adhan · Sjalkar, Kazachstan"), (AdhanHistoric, "Adhan · Hidjaz, eind 19e eeuw, wasrol"), (AdhanAzeez, "Adhan · Aaqib Azeez"), (AdhanAndrewler, "Adhan · opgenomen door Andrewler"), (AdhanFajrMalmo, "Fajr-adhan · Moskee van Malmö, Zweden"), (FajrSound, "Fajr-adhan"), (SameAsOthers, "Zoals de andere gebeden"),
    (Position, "Positie"), (PlaceAuto, "Auto"), (PlaceClock, "Bij de klok"), (PlaceStart, "Bij Start"), (Shows, "Toont"), (PartLogo, "Logo"), (PartPrayer, "Gebed"), (PartTime, "Tijd"), (PartCountdown, "Aftellen"), (PartBar, "Voortgang"), (PartDate, "Datum"), (PartNext, "Volgende"), (PartTimes, "Tijden"), (Size, "Grootte"), (Small, "Klein"), (Medium, "Middel"), (Large, "Groot"),
    (Hadith, "Hadith"), (HadithOfDay, "Hadith van de dag"), (Nawawi, "De veertig hadiths van an-Nawawi"), (InEnglish, "Engelse vertaling"), (AdhanCasablanca, "Adhan · Hassan II-moskee, Casablanca"), (AdhanFakhri, "Adhan · Sabah Fakhri"), (AdhanCalm, "Adhan · rustige stem"), (QuranFatiha, "Koran · Al-Fatiha · Mishary Alafasy"), (Downloading, "Downloaden…"), (Stop, "Stop"), (DownloadOnce, "Eenmalig gedownload, daarna offline"), (OnThisPc, "Op deze pc"), (BuiltIn, "Ingebouwd, geen download"),
    (Practice, "Praktijk"), (Tasbih, "Tasbih"), (FreeCount, "Vrij"), (Reset, "Opnieuw"), (PrayerLog, "Gebedslogboek"), (StreakDays, "dagen op rij"), (PrayedToday, "vandaag gebeden"), (TasbihHint, "Klik op de ring of druk op Spatie"), (MarkHint, "Klik op een gebed bij Vandaag, of op een stip hier, om het af te vinken"), (Done, "Klaar"),
    (Next, "Volgend gebed"), (Remaining, "Resterend"), (Today, "Vandaag"), (Month, "Maand"), (Qibla, "Qibla"), (Place, "Plaats"),
    (Settings, "Instellingen"), (OpenStudio, "3ibada openen"), (Quit, "Afsluiten"), (Close, "Sluiten"),
    (SrcHabous, "Ministerie van Habous · officieel"), (SrcAlAdhan, "AlAdhan · wereldwijd"), (SrcOffline, "Astronomische berekening offline"),
    (Syncing, "Synchroniseren…"), (Language, "Taal"), (Theme, "Thema"), (ThemeSystem, "Systeem"), (ThemeLight, "Licht"), (ThemeDark, "Donker"),
    (Hour24, "24-uursklok"), (Pill, "Taakbalk"), (PillShift, "Afstand tot het systeemvak"), (Widget, "Bureaubladwidget"),
    (WidgetLock, "Positie vergrendelen"), (WidgetOpacity, "Dekking"), (Autostart, "Starten met Windows"), (StartMenuShortcut, "Snelkoppeling in het Startmenu"), (DesktopShortcut, "Snelkoppeling op het bureaublad"), (ShortcutOffer, "3ibada toevoegen aan het Startmenu en bureaublad?"), (AddShortcuts, "Toevoegen"), (NotNow, "Niet nu"), (Sound, "Adhan-geluid"),
    (SoundMelodic, "Hijaz-melodie"), (SoundChime, "Klokje"), (SoundCustom, "Eigen bestand"), (SoundSilent, "Stil"),
    (Test, "Testen"), (Choose, "Bestand kiezen"), (Reminder, "Herinnering voor het gebed (min)"), (Alerts, "Melding per gebed"),
    (SearchHint, "Zoek in 190 Marokkaanse steden"), (SearchOnline, "Wereldwijd zoeken"), (Method, "Berekeningsmethode"),
    (AsrSchool, "School voor Asr"), (AsrMaliki, "Maliki"), (AsrShafii, "Shafi'i"), (AsrHanbali, "Hanbali"), (AsrNote, "Maliki, Shafi'i, Hanbali: Asr begint als de schaduw even lang is als het voorwerp. Hanafi: twee keer zo lang, dus later."), (AsrHanafi, "Hanafi"), (Offsets, "Minuten bijstellen"),
    (Export, "CSV exporteren"), (Bearing, "Richting"), (Distance, "Afstand"), (Exported, "Opgeslagen in"), (NoResults, "Geen resultaten"),
    (Official, "Officiële steden"), (Worldwide, "Wereldwijd"), (Hide, "Verbergen"), (TimeFor, "Het is tijd voor"), (In, "over"),
    (MinShort, "min"), (Off, "Uit"), (On, "Aan"), (Display, "Weergave"), (Startup, "Opstarten"), (Notifications, "Meldingen"),
    (Location, "Locatie"), (Eco, "Energiebesparing actief"), (Previous, "Vorige"), (NextMonth, "Volgende"), (Sunrise, "Zonsopgang"),
    (FileNone, "Geen bestand gekozen"), (SearchPlaceholder, "Zoek een stad…"), (LockScreen, "Vergrendelscherm"),
    (LockSync, "Kaart bij elk gebed bijwerken"), (LockApply, "Nu toepassen"), (LockRestore, "Origineel terugzetten"),
    (LockRight, "Rechts"), (LockLeft, "Links"), (LockNote, "De kaart staat halverwege aan de zijkant en bedekt de Windows 11-widget en statuspictogrammen niet."),
    (LockDone, "Vergrendelscherm bijgewerkt"), (LockFailed, "Vergrendelscherm kon niet worden gewijzigd"), (LockRestored, "Originele afbeelding teruggezet"),
    (Imsak, "Imsak"), (Iftar, "Iftar"), (Suhoor, "Suhoor"), (Ramadan, "Ramadan"), (RamadanDay, "dag"), (Jumua, "Vrijdaggebed"),
    (JumuaSub, "over 45 min · tijd om je klaar te maken"), (Kahf, "Soera al-Kahf"), (KahfSub, "Soenna van vrijdag"),
    (MorningAdhkar, "Ochtend-adhkar"), (EveningAdhkar, "Avond-adhkar"), (AdhkarSub, "Een paar minuten gedenken"),
    (Tomorrow, "Morgen"), (NextEvent, "Volgende gebeurtenis"), (Days, "dagen"), (Reminders, "Herinneringen"),
    (RamadanMode, "Ramadanmodus (suhoor, imsak, iftar)"), (ImsakMin, "Imsak voor Fajr (min)"), (SuhoorMin, "Suhoor-herinnering voor Fajr (min)"),
    (FridayRem, "Vrijdag: al-Kahf en vrijdaggebed"), (AdhkarRem, "Ochtend- en avond-adhkar"), (EventRem, "Herinner me de avond ervoor"),
    (Hotkey, "Win+Alt+P opent het paneel"), (Hijri, "Hidjri"), (Event, "Gebeurtenis"), (Today2, "vandaag"), (CardSide, "Positie van de kaart"),
    (Appearance, "Lettertypen en afbeeldingen"), (ArabicFont, "Arabisch lettertype"), (LatinFont, "Latijns lettertype"), (LoadFont, "Lettertypebestand laden"), (Picture, "Kopafbeelding"), (NoPicture, "Geen (zellige-patroon)"), (DailyPicture, "Afbeelding van de dag"), (PicLock, "Afbeelding op het vergrendelscherm gebruiken"), (DefaultFont, "Standaard"),
];

static TR: Table = &[
    (AdhanMecca, "Ezan · Mescid-i Haram, Mekke"), (AdhanMedina, "Ezan · Mescid-i Nebevi, Medine"), (AdhanShalkar, "Ezan · Şalkar, Kazakistan"), (AdhanHistoric, "Ezan · Hicaz, 1800'lerin sonu, mum silindir"), (AdhanAzeez, "Ezan · Aakib Aziz"), (AdhanAndrewler, "Ezan · Andrewler kaydı"), (AdhanFajrMalmo, "Sabah ezanı · Malmö Camii, İsveç"), (FajrSound, "Sabah ezanı"), (SameAsOthers, "Diğer namazlarla aynı"),
    (Position, "Konum"), (PlaceAuto, "Otomatik"), (PlaceClock, "Saatin yanında"), (PlaceStart, "Başlat yanında"), (Shows, "Gösterir"), (PartLogo, "Logo"), (PartPrayer, "Namaz"), (PartTime, "Saat"), (PartCountdown, "Geri sayım"), (PartBar, "İlerleme"), (PartDate, "Tarih"), (PartNext, "Sıradaki"), (PartTimes, "Vakitler"), (Size, "Boyut"), (Small, "Küçük"), (Medium, "Orta"), (Large, "Büyük"),
    (Hadith, "Hadis"), (HadithOfDay, "Günün hadisi"), (Nawawi, "Nevevî'nin Kırk Hadisi"), (InEnglish, "İngilizce çeviri"), (AdhanCasablanca, "Ezan · II. Hasan Camii, Kazablanka"), (AdhanFakhri, "Ezan · Sabah Fahri"), (AdhanCalm, "Ezan · sakin ses"), (QuranFatiha, "Kur'an · Fatiha · Mişari Raşid el-Afasi"), (Downloading, "İndiriliyor…"), (Stop, "Durdur"), (DownloadOnce, "Bir kez indirilir, sonra çevrimdışı çalışır"), (OnThisPc, "Bu bilgisayarda"), (BuiltIn, "Yerleşik, indirme yok"),
    (Practice, "İbadetlerim"), (Tasbih, "Tesbih"), (FreeCount, "Serbest"), (Reset, "Sıfırla"), (PrayerLog, "Namaz kaydı"), (StreakDays, "gün üst üste"), (PrayedToday, "bugün kılındı"), (TasbihHint, "Halkaya tıklayın veya Boşluk tuşuna basın"), (MarkHint, "İşaretlemek için Bugün sekmesindeki bir namaza veya buradaki bir noktaya tıklayın"), (Done, "Tamamlandı"),
    (Next, "Sıradaki namaz"), (Remaining, "Kalan"), (Today, "Bugün"), (Month, "Ay"), (Qibla, "Kıble"), (Place, "Konum"),
    (Settings, "Ayarlar"), (OpenStudio, "3ibada'yı aç"), (Quit, "Çık"), (Close, "Kapat"),
    (SrcHabous, "Habous Bakanlığı · resmî"), (SrcAlAdhan, "AlAdhan · dünya geneli"), (SrcOffline, "Çevrimdışı astronomik hesap"),
    (Syncing, "Eşitleniyor…"), (Language, "Dil"), (Theme, "Tema"), (ThemeSystem, "Sistem"), (ThemeLight, "Açık"), (ThemeDark, "Koyu"),
    (Hour24, "24 saat biçimi"), (Pill, "Görev çubuğu"), (PillShift, "Bildirim alanına uzaklık"), (Widget, "Masaüstü bileşeni"),
    (WidgetLock, "Konumu kilitle"), (WidgetOpacity, "Opaklık"), (Autostart, "Windows ile başlat"), (StartMenuShortcut, "Başlat menüsü kısayolu"), (DesktopShortcut, "Masaüstü kısayolu"), (ShortcutOffer, "3ibada Başlat menüsüne ve masaüstüne eklensin mi?"), (AddShortcuts, "Ekle"), (NotNow, "Şimdi değil"), (Sound, "Ezan sesi"),
    (SoundMelodic, "Hicaz ezgisi"), (SoundChime, "Zil"), (SoundCustom, "Özel dosya"), (SoundSilent, "Sessiz"),
    (Test, "Dene"), (Choose, "Dosya seç"), (Reminder, "Namazdan önce hatırlatma (dk)"), (Alerts, "Namaz başına uyarı"),
    (SearchHint, "190 Fas şehrinde ara"), (SearchOnline, "Dünya genelinde ara"), (Method, "Hesaplama yöntemi"),
    (AsrSchool, "İkindi mezhebi"), (AsrMaliki, "Maliki"), (AsrShafii, "Şafii"), (AsrHanbali, "Hanbeli"), (AsrNote, "Maliki, Şafii, Hanbeli: ikindi, gölge cismin boyuna eşit olunca girer. Hanefi: iki katı olunca, yani daha geç."), (AsrHanafi, "Hanefi"), (Offsets, "Dakika düzeltmesi"),
    (Export, "CSV dışa aktar"), (Bearing, "Yön"), (Distance, "Mesafe"), (Exported, "Kaydedildi:"), (NoResults, "Sonuç yok"),
    (Official, "Resmî şehirler"), (Worldwide, "Dünya geneli"), (Hide, "Gizle"), (TimeFor, "Vakit girdi:"), (In, ""),
    (MinShort, "dk"), (Off, "Kapalı"), (On, "Açık"), (Display, "Görünüm"), (Startup, "Başlangıç"), (Notifications, "Bildirimler"),
    (Location, "Konum"), (Eco, "Düşük güç modu açık"), (Previous, "Önceki"), (NextMonth, "Sonraki"), (Sunrise, "Güneş doğuşu"),
    (FileNone, "Dosya seçilmedi"), (SearchPlaceholder, "Şehir ara…"), (LockScreen, "Kilit ekranı"),
    (LockSync, "Kartı her namazda güncelle"), (LockApply, "Şimdi uygula"), (LockRestore, "Orijinali geri yükle"),
    (LockRight, "Sağ"), (LockLeft, "Sol"), (LockNote, "Kart ekranın ortasında, yan tarafta durur; Windows 11 bileşenini ve durum simgelerini kapatmaz."),
    (LockDone, "Kilit ekranı güncellendi"), (LockFailed, "Kilit ekranı değiştirilemedi"), (LockRestored, "Orijinal resim geri yüklendi"),
    (Imsak, "İmsak"), (Iftar, "İftar"), (Suhoor, "Sahur"), (Ramadan, "Ramazan"), (RamadanDay, "gün"), (Jumua, "Cuma namazı"),
    (JumuaSub, "45 dk sonra · hazırlanma vakti"), (Kahf, "Kehf Suresi"), (KahfSub, "Cuma sünneti"),
    (MorningAdhkar, "Sabah zikirleri"), (EveningAdhkar, "Akşam zikirleri"), (AdhkarSub, "Birkaç dakikalık zikir"),
    (Tomorrow, "Yarın"), (NextEvent, "Sıradaki gün"), (Days, "gün sonra"), (Reminders, "Hatırlatmalar"),
    (RamadanMode, "Ramazan modu (sahur, imsak, iftar)"), (ImsakMin, "Sabahtan önce imsak (dk)"), (SuhoorMin, "Sabahtan önce sahur hatırlatması (dk)"),
    (FridayRem, "Cuma: Kehf ve Cuma namazı"), (AdhkarRem, "Sabah ve akşam zikirleri"), (EventRem, "Önemli günleri arifesinde hatırlat"),
    (Hotkey, "Win+Alt+P paneli açar"), (Hijri, "Hicri"), (Event, "Önemli gün"), (Today2, "bugün"), (CardSide, "Kartın konumu"),
    (Appearance, "Yazı tipleri ve resimler"), (ArabicFont, "Arapça yazı tipi"), (LatinFont, "Latin yazı tipi"), (LoadFont, "Yazı tipi dosyası yükle"), (Picture, "Başlık resmi"), (NoPicture, "Yok (zellige deseni)"), (DailyPicture, "Günün resmi"), (PicLock, "Resmi kilit ekranında kullan"), (DefaultFont, "Varsayılan"),
];

static ID: Table = &[
    (AdhanMecca, "Azan · Masjidil Haram, Mekah"), (AdhanMedina, "Azan · Masjid Nabawi, Madinah"), (AdhanShalkar, "Azan · Shalkar, Kazakhstan"), (AdhanHistoric, "Azan · Hijaz, akhir 1800-an, silinder lilin"), (AdhanAzeez, "Azan · Aaqib Azeez"), (AdhanAndrewler, "Azan · rekaman Andrewler"), (AdhanFajrMalmo, "Azan Subuh · Masjid Malmö, Swedia"), (FajrSound, "Azan Subuh"), (SameAsOthers, "Sama seperti salat lainnya"),
    (Position, "Posisi"), (PlaceAuto, "Otomatis"), (PlaceClock, "Dekat jam"), (PlaceStart, "Dekat Start"), (Shows, "Tampilkan"), (PartLogo, "Logo"), (PartPrayer, "Salat"), (PartTime, "Waktu"), (PartCountdown, "Hitung mundur"), (PartBar, "Progres"), (PartDate, "Tanggal"), (PartNext, "Berikutnya"), (PartTimes, "Jadwal"), (Size, "Ukuran"), (Small, "Kecil"), (Medium, "Sedang"), (Large, "Besar"),
    (Hadith, "Hadis"), (HadithOfDay, "Hadis hari ini"), (Nawawi, "Hadis Arbain an-Nawawi"), (InEnglish, "Terjemahan bahasa Inggris"), (AdhanCasablanca, "Azan · Masjid Hassan II, Casablanca"), (AdhanFakhri, "Azan · Sabah Fakhri"), (AdhanCalm, "Azan · suara tenang"), (QuranFatiha, "Al-Qur'an · Al-Fatihah · Mishary Alafasy"), (Downloading, "Mengunduh…"), (Stop, "Hentikan"), (DownloadOnce, "Diunduh sekali, lalu bisa luring"), (OnThisPc, "Di PC ini"), (BuiltIn, "Bawaan, tanpa unduhan"),
    (Practice, "Ibadahku"), (Tasbih, "Tasbih"), (FreeCount, "Bebas"), (Reset, "Ulang"), (PrayerLog, "Catatan salat"), (StreakDays, "hari berturut-turut"), (PrayedToday, "hari ini"), (TasbihHint, "Klik cincin atau tekan Spasi"), (MarkHint, "Klik salat di Hari ini, atau titik di sini, untuk menandainya"), (Done, "Selesai"),
    (Next, "Salat berikutnya"), (Remaining, "Tersisa"), (Today, "Hari ini"), (Month, "Bulan"), (Qibla, "Kiblat"), (Place, "Lokasi"),
    (Settings, "Pengaturan"), (OpenStudio, "Buka 3ibada"), (Quit, "Keluar"), (Close, "Tutup"),
    (SrcHabous, "Kementerian Habous · resmi"), (SrcAlAdhan, "AlAdhan · seluruh dunia"), (SrcOffline, "Perhitungan astronomis luring"),
    (Syncing, "Menyinkronkan…"), (Language, "Bahasa"), (Theme, "Tema"), (ThemeSystem, "Sistem"), (ThemeLight, "Terang"), (ThemeDark, "Gelap"),
    (Hour24, "Format 24 jam"), (Pill, "Bilah tugas"), (PillShift, "Jarak dari area notifikasi"), (Widget, "Widget desktop"),
    (WidgetLock, "Kunci posisi"), (WidgetOpacity, "Opasitas"), (Autostart, "Mulai bersama Windows"), (StartMenuShortcut, "Pintasan di menu Start"), (DesktopShortcut, "Pintasan di desktop"), (ShortcutOffer, "Tambahkan 3ibada ke menu Start dan desktop?"), (AddShortcuts, "Tambah"), (NotNow, "Nanti saja"), (Sound, "Suara azan"),
    (SoundMelodic, "Melodi Hijaz"), (SoundChime, "Lonceng"), (SoundCustom, "Berkas sendiri"), (SoundSilent, "Senyap"),
    (Test, "Coba"), (Choose, "Pilih berkas"), (Reminder, "Pengingat sebelum salat (menit)"), (Alerts, "Peringatan per salat"),
    (SearchHint, "Cari di 190 kota Maroko"), (SearchOnline, "Cari di seluruh dunia"), (Method, "Metode perhitungan"),
    (AsrSchool, "Mazhab Asar"), (AsrMaliki, "Maliki"), (AsrShafii, "Syafi'i"), (AsrHanbali, "Hanbali"), (AsrNote, "Maliki, Syafi'i, Hanbali: Asar masuk saat bayangan sama panjang dengan bendanya. Hanafi: saat dua kali lipat, jadi lebih lambat."), (AsrHanafi, "Hanafi"), (Offsets, "Penyesuaian menit"),
    (Export, "Ekspor CSV"), (Bearing, "Arah"), (Distance, "Jarak"), (Exported, "Disimpan di"), (NoResults, "Tidak ada hasil"),
    (Official, "Kota resmi"), (Worldwide, "Seluruh dunia"), (Hide, "Sembunyikan"), (TimeFor, "Waktunya"), (In, "dalam"),
    (MinShort, "mnt"), (Off, "Mati"), (On, "Nyala"), (Display, "Tampilan"), (Startup, "Mulai"), (Notifications, "Notifikasi"),
    (Location, "Lokasi"), (Eco, "Mode hemat daya aktif"), (Previous, "Sebelumnya"), (NextMonth, "Berikutnya"), (Sunrise, "Matahari terbit"),
    (FileNone, "Belum ada berkas"), (SearchPlaceholder, "Cari kota…"), (LockScreen, "Layar kunci"),
    (LockSync, "Perbarui kartu setiap waktu salat"), (LockApply, "Terapkan sekarang"), (LockRestore, "Pulihkan gambar asli"),
    (LockRight, "Kanan"), (LockLeft, "Kiri"), (LockNote, "Kartu berada di tengah, di samping layar, sehingga tidak menutupi widget Windows 11 atau ikon status."),
    (LockDone, "Layar kunci diperbarui"), (LockFailed, "Gagal mengubah layar kunci"), (LockRestored, "Gambar asli dipulihkan"),
    (Imsak, "Imsak"), (Iftar, "Berbuka"), (Suhoor, "Sahur"), (Ramadan, "Ramadan"), (RamadanDay, "hari ke-"), (Jumua, "Salat Jumat"),
    (JumuaSub, "dalam 45 menit · waktunya bersiap"), (Kahf, "Surah al-Kahfi"), (KahfSub, "Sunah hari Jumat"),
    (MorningAdhkar, "Zikir pagi"), (EveningAdhkar, "Zikir petang"), (AdhkarSub, "Beberapa menit berzikir"),
    (Tomorrow, "Besok"), (NextEvent, "Hari besar berikutnya"), (Days, "hari"), (Reminders, "Pengingat"),
    (RamadanMode, "Mode Ramadan (sahur, imsak, berbuka)"), (ImsakMin, "Imsak sebelum Subuh (menit)"), (SuhoorMin, "Pengingat sahur sebelum Subuh (menit)"),
    (FridayRem, "Jumat: al-Kahfi dan salat Jumat"), (AdhkarRem, "Zikir pagi dan petang"), (EventRem, "Ingatkan pada malam hari besar"),
    (Hotkey, "Win+Alt+P membuka panel"), (Hijri, "Hijriah"), (Event, "Hari besar"), (Today2, "hari ini"), (CardSide, "Posisi kartu"),
    (Appearance, "Fon dan gambar"), (ArabicFont, "Fon Arab"), (LatinFont, "Fon Latin"), (LoadFont, "Muat berkas fon"), (Picture, "Gambar kepala"), (NoPicture, "Tidak ada (pola zellige)"), (DailyPicture, "Gambar hari ini"), (PicLock, "Gunakan gambar di layar kunci"), (DefaultFont, "Bawaan"),
];

fn table(lang: Lang) -> Option<Table> {
    match lang { Lang::Es => Some(ES), Lang::De => Some(DE), Lang::Nl => Some(NL), Lang::Tr => Some(TR), Lang::Id => Some(ID), _ => None }
}

pub fn t(lang: Lang, k: K) -> Option<&'static str> {
    table(lang)?.iter().find(|(key, _)| *key == k).map(|(_, s)| *s)
}

pub fn prayer(lang: Lang, p: Prayer) -> Option<&'static str> {
    let names: [&str; 6] = match lang {
        Lang::Tr => ["Sabah", "Güneş", "Öğle", "İkindi", "Akşam", "Yatsı"],
        Lang::Id => ["Subuh", "Terbit", "Zuhur", "Asar", "Magrib", "Isya"],
        Lang::Es | Lang::De | Lang::Nl => ["Fajr", "Shuruq", "Dhuhr", "Asr", "Maghrib", "Isha"],
        _ => return None,
    };
    Some(names[p.idx()])
}

pub fn weekday(lang: Lang, i: usize) -> Option<&'static str> {
    let d: [&str; 7] = match lang {
        Lang::Es => ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
        Lang::De => ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
        Lang::Nl => ["ma", "di", "wo", "do", "vr", "za", "zo"],
        Lang::Tr => ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"],
        Lang::Id => ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"],
        _ => return None,
    };
    Some(d[i])
}

pub fn month(lang: Lang, i: usize) -> Option<&'static str> {
    let m: [&str; 12] = match lang {
        Lang::Es => ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
        Lang::De => ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
        Lang::Nl => ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"],
        Lang::Tr => ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"],
        Lang::Id => ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"],
        _ => return None,
    };
    Some(m[i])
}

pub fn remaining(lang: Lang, h: i64, m: i64) -> Option<String> {
    Some(match lang {
        Lang::Es => if h > 0 { format!("en {h} h {m} min") } else { format!("en {m} min") },
        Lang::De => if h > 0 { format!("in {h} Std. {m} Min.") } else { format!("in {m} Min.") },
        Lang::Nl => if h > 0 { format!("over {h} u {m} min") } else { format!("over {m} min") },
        Lang::Tr => if h > 0 { format!("{h} sa {m} dk sonra") } else { format!("{m} dk sonra") },
        Lang::Id => if h > 0 { format!("{h} jam {m} menit lagi") } else { format!("{m} menit lagi") },
        _ => return None,
    })
}

pub fn event(lang: Lang, e: Ev) -> Option<&'static str> {
    use Ev::*;
    let i = match e { NewYear => 0, Ashura => 1, Mawlid => 2, IsraMiraj => 3, MidShaban => 4, RamadanStart => 5, LaylatQadr => 6, EidFitr => 7, Arafah => 8, EidAdha => 9, WhiteDay => 10 };
    let n: [&str; 11] = match lang {
        Lang::Es => ["Año Nuevo islámico", "Ashura", "Mawlid", "Isra y Miraj", "Mitad de Shaabán", "Inicio del Ramadán", "Laylat al-Qadr (27)", "Eid al-Fitr", "Día de Arafat", "Eid al-Adha", "Días blancos (ayuno)"],
        Lang::De => ["Islamisches Neujahr", "Aschura", "Mawlid", "Isra und Miraj", "Mitte Schaban", "Beginn des Ramadan", "Laylat al-Qadr (27.)", "Fastenbrechenfest", "Tag von Arafat", "Opferfest", "Weiße Tage (Fasten)"],
        Lang::Nl => ["Islamitisch Nieuwjaar", "Ashura", "Mawlid", "Isra en Miraj", "Halverwege Sha'ban", "Begin van de Ramadan", "Laylat al-Qadr (27)", "Suikerfeest", "Dag van Arafat", "Offerfeest", "Witte dagen (vasten)"],
        Lang::Tr => ["Hicri Yılbaşı", "Aşure", "Mevlid Kandili", "Miraç Kandili", "Berat Kandili", "Ramazan'ın ilk günü", "Kadir Gecesi (27)", "Ramazan Bayramı", "Arefe (Arafat)", "Kurban Bayramı", "Eyyam-ı Biyz (oruç)"],
        Lang::Id => ["Tahun Baru Islam", "Asyura", "Maulid Nabi", "Isra Mikraj", "Nisfu Syakban", "Awal Ramadan", "Lailatul Qadar (27)", "Idulfitri", "Hari Arafah", "Iduladha", "Ayyamul Bidh (puasa)"],
        _ => return None,
    };
    Some(n[i])
}
