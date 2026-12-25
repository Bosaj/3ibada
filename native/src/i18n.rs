//! English / Français / العربية strings. Digits stay Latin, as on Moroccan timetables.
use crate::model::{Lang, Prayer, Source};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    Next, Remaining, Today, Month, Qibla, Place, Settings, OpenStudio, Quit, Close,
    SrcHabous, SrcAlAdhan, SrcOffline, Syncing, Language, Theme, ThemeSystem, ThemeLight, ThemeDark,
    Hour24, Pill, PillShift, Widget, WidgetLock, WidgetOpacity, Autostart, StartMenuShortcut, DesktopShortcut, ShortcutOffer, AddShortcuts, NotNow, Sound, SoundMelodic,
    SoundChime, SoundCustom, SoundSilent, Test, Choose, Reminder, Alerts, SearchHint, SearchOnline,
    Method, AsrSchool, AsrMaliki, AsrShafii, AsrHanbali, AsrHanafi, AsrNote, Offsets, Export, Bearing, Distance, Exported,
    NoResults, Official, Worldwide, Pin, Unpin, Hide, TimeFor, In, MinShort, Off, On, Display,
    Startup, Notifications, Location, Eco, Previous, NextMonth, Sunrise, FileNone, Tab, SearchPlaceholder,
    LockScreen, LockSync, LockApply, LockRestore, LockRight, LockLeft, LockNote, LockDone, LockFailed, LockRestored,
    Imsak, Iftar, Suhoor, Ramadan, RamadanDay, Jumua, JumuaSub, Kahf, KahfSub, MorningAdhkar, EveningAdhkar, AdhkarSub,
    Tomorrow, NextEvent, Days, Reminders, RamadanMode, ImsakMin, SuhoorMin, FridayRem, AdhkarRem, EventRem, Hotkey, Hijri, Event, Today2, CardSide, Appearance, ArabicFont, LatinFont, LoadFont, Picture, NoPicture, DailyPicture, PicLock, DefaultFont,
    Practice, Tasbih, FreeCount, Reset, PrayerLog, StreakDays, PrayedToday, TasbihHint, MarkHint, Done,
    Hadith, HadithOfDay, Nawawi, InEnglish, AdhanCasablanca, AdhanFakhri, AdhanCalm, QuranFatiha, Downloading, Stop, DownloadOnce, OnThisPc, BuiltIn,
    AdhanMecca, AdhanMedina, AdhanShalkar, AdhanHistoric, AdhanAzeez, AdhanAndrewler, AdhanFajrMalmo, FajrSound, SameAsOthers,
    Position, PlaceAuto, PlaceClock, PlaceStart, Shows, PartLogo, PartPrayer, PartTime, PartCountdown, PartBar, PartDate, PartNext, PartTimes, Size, Small, Medium, Large,
}

pub fn t(lang: Lang, k: K) -> &'static str {
    if let Some(s) = crate::i18n_extra::t(lang, k) { return s; }
    base(lang, k)
}

fn base(lang: Lang, k: K) -> &'static str {
    use K::*;
    use Lang::*;
    match (k, lang) {
        (Next, Ar) => "الصلاة القادمة", (Next, Fr) => "Prochaine prière", (Next, _) => "Next prayer",
        (Remaining, Ar) => "المتبقي", (Remaining, Fr) => "Reste", (Remaining, _) => "Remaining",
        (Today, Ar) => "اليوم", (Today, Fr) => "Aujourd'hui", (Today, _) => "Today",
        (Month, Ar) => "الشهر", (Month, Fr) => "Mois", (Month, _) => "Month",
        (Qibla, Ar) => "القبلة", (Qibla, Fr) => "Qibla", (Qibla, _) => "Qibla",
        (Place, Ar) => "المدينة", (Place, Fr) => "Lieu", (Place, _) => "Place",
        (Settings, Ar) => "الإعدادات", (Settings, Fr) => "Réglages", (Settings, _) => "Settings",
        (OpenStudio, Ar) => "فتح عبادة", (OpenStudio, Fr) => "Ouvrir 3ibada", (OpenStudio, _) => "Open 3ibada",
        (Quit, Ar) => "إغلاق", (Quit, Fr) => "Quitter", (Quit, _) => "Quit",
        (Close, Ar) => "إغلاق", (Close, Fr) => "Fermer", (Close, _) => "Close",
        (SrcHabous, Ar) => "وزارة الأوقاف والشؤون الإسلامية", (SrcHabous, Fr) => "Ministère des Habous · officiel", (SrcHabous, _) => "Ministry of Habous · official",
        (SrcAlAdhan, Ar) => "AlAdhan · مواقيت عالمية", (SrcAlAdhan, Fr) => "AlAdhan · horaires mondiaux", (SrcAlAdhan, _) => "AlAdhan · worldwide",
        (SrcOffline, Ar) => "حساب فلكي بدون إنترنت", (SrcOffline, Fr) => "Calcul astronomique hors ligne", (SrcOffline, _) => "Offline astronomical calculation",
        (Syncing, Ar) => "جارٍ التحديث…", (Syncing, Fr) => "Synchronisation…", (Syncing, _) => "Syncing…",
        (Language, Ar) => "اللغة", (Language, Fr) => "Langue", (Language, _) => "Language",
        (Theme, Ar) => "المظهر", (Theme, Fr) => "Thème", (Theme, _) => "Theme",
        (ThemeSystem, Ar) => "النظام", (ThemeSystem, Fr) => "Système", (ThemeSystem, _) => "System",
        (ThemeLight, Ar) => "فاتح", (ThemeLight, Fr) => "Clair", (ThemeLight, _) => "Light",
        (ThemeDark, Ar) => "داكن", (ThemeDark, Fr) => "Sombre", (ThemeDark, _) => "Dark",
        (Hour24, Ar) => "نظام 24 ساعة", (Hour24, Fr) => "Format 24 h", (Hour24, _) => "24-hour clock",
        (Pill, Ar) => "شريط المهام", (Pill, Fr) => "Barre des tâches", (Pill, _) => "Taskbar",
        (PillShift, Ar) => "إزاحة عن منطقة الإشعارات", (PillShift, Fr) => "Décalage de la zone de notification", (PillShift, _) => "Offset from the tray",
        (Widget, Ar) => "أداة سطح المكتب", (Widget, Fr) => "Widget de bureau", (Widget, _) => "Desktop widget",
        (WidgetLock, Ar) => "تثبيت الموضع", (WidgetLock, Fr) => "Verrouiller la position", (WidgetLock, _) => "Lock position",
        (WidgetOpacity, Ar) => "الشفافية", (WidgetOpacity, Fr) => "Opacité", (WidgetOpacity, _) => "Opacity",
        (Autostart, Ar) => "التشغيل مع ويندوز", (Autostart, Fr) => "Lancer avec Windows", (Autostart, _) => "Start with Windows",
        (StartMenuShortcut, Ar) => "اختصار في قائمة ابدأ", (StartMenuShortcut, Fr) => "Raccourci dans le menu Démarrer", (StartMenuShortcut, _) => "Start menu shortcut",
        (DesktopShortcut, Ar) => "اختصار على سطح المكتب", (DesktopShortcut, Fr) => "Raccourci sur le Bureau", (DesktopShortcut, _) => "Desktop shortcut",
        (ShortcutOffer, Ar) => "أضف عبادة إلى قائمة ابدأ وسطح المكتب", (ShortcutOffer, Fr) => "Ajouter 3ibada au menu Démarrer et au Bureau ?", (ShortcutOffer, _) => "Add 3ibada to the Start menu and desktop?",
        (AddShortcuts, Ar) => "أضف", (AddShortcuts, Fr) => "Ajouter", (AddShortcuts, _) => "Add",
        (NotNow, Ar) => "ليس الآن", (NotNow, Fr) => "Plus tard", (NotNow, _) => "Not now",
        (Sound, Ar) => "صوت الأذان", (Sound, Fr) => "Son de l'adhan", (Sound, _) => "Adhan sound",
        (SoundMelodic, Ar) => "لحن حجاز", (SoundMelodic, Fr) => "Mélodie Hijaz", (SoundMelodic, _) => "Hijaz melody",
        (SoundChime, Ar) => "جرس", (SoundChime, Fr) => "Carillon", (SoundChime, _) => "Chime",
        (SoundCustom, Ar) => "ملف خاص", (SoundCustom, Fr) => "Fichier perso", (SoundCustom, _) => "Custom file",
        (SoundSilent, Ar) => "صامت", (SoundSilent, Fr) => "Silencieux", (SoundSilent, _) => "Silent",
        (Test, Ar) => "تجربة", (Test, Fr) => "Tester", (Test, _) => "Test",
        (Choose, Ar) => "اختيار ملف", (Choose, Fr) => "Choisir", (Choose, _) => "Choose file",
        (Reminder, Ar) => "تنبيه قبل الصلاة (دقائق)", (Reminder, Fr) => "Rappel avant la prière (min)", (Reminder, _) => "Reminder before prayer (min)",
        (Alerts, Ar) => "تنبيهات الصلوات", (Alerts, Fr) => "Alertes par prière", (Alerts, _) => "Alert per prayer",
        (SearchHint, Ar) => "ابحث في 190 مدينة مغربية", (SearchHint, Fr) => "Cherchez parmi 190 villes marocaines", (SearchHint, _) => "Search 190 Moroccan cities",
        (SearchOnline, Ar) => "بحث عالمي", (SearchOnline, Fr) => "Recherche mondiale", (SearchOnline, _) => "Search worldwide",
        (Method, Ar) => "طريقة الحساب", (Method, Fr) => "Méthode de calcul", (Method, _) => "Calculation method",
        (AsrSchool, Ar) => "مذهب العصر", (AsrSchool, Fr) => "École pour l'Asr", (AsrSchool, _) => "Asr school",
        (AsrMaliki, Ar) => "مالكي", (AsrMaliki, Fr) => "Malikite", (AsrMaliki, _) => "Maliki",
        (AsrShafii, Ar) => "شافعي", (AsrShafii, Fr) => "Chaféite", (AsrShafii, _) => "Shafi'i",
        (AsrHanbali, Ar) => "حنبلي", (AsrHanbali, Fr) => "Hanbalite", (AsrHanbali, _) => "Hanbali",
        (AsrNote, Ar) => "المالكي والشافعي والحنبلي: يدخل العصر حين يصير ظل الشيء مثله. الحنفي: حين يصير مثليه، فيتأخر العصر.",
        (AsrNote, Fr) => "Malikite, chaféite, hanbalite : l'Asr commence quand l'ombre égale l'objet. Hanafite : quand elle fait le double, donc plus tard.",
        (AsrNote, _) => "Maliki, Shafi'i, Hanbali: Asr begins when a shadow equals the object's length. Hanafi: when it is twice as long, so later.",
        (AsrHanafi, Ar) => "حنفي", (AsrHanafi, Fr) => "Hanafite", (AsrHanafi, _) => "Hanafi",
        (Offsets, Ar) => "تعديل الدقائق", (Offsets, Fr) => "Ajustement (min)", (Offsets, _) => "Minute adjustment",
        (Export, Ar) => "تصدير CSV", (Export, Fr) => "Exporter en CSV", (Export, _) => "Export CSV",
        (Bearing, Ar) => "الاتجاه", (Bearing, Fr) => "Cap", (Bearing, _) => "Bearing",
        (Distance, Ar) => "المسافة", (Distance, Fr) => "Distance", (Distance, _) => "Distance",
        (Exported, Ar) => "تم الحفظ في", (Exported, Fr) => "Enregistré dans", (Exported, _) => "Saved to",
        (NoResults, Ar) => "لا نتائج", (NoResults, Fr) => "Aucun résultat", (NoResults, _) => "No results",
        (Official, Ar) => "مدن رسمية", (Official, Fr) => "Villes officielles", (Official, _) => "Official cities",
        (Worldwide, Ar) => "حول العالم", (Worldwide, Fr) => "Dans le monde", (Worldwide, _) => "Worldwide",
        (Pin, Ar) => "تثبيت", (Pin, Fr) => "Épingler", (Pin, _) => "Pin",
        (Unpin, Ar) => "إلغاء التثبيت", (Unpin, Fr) => "Détacher", (Unpin, _) => "Unpin",
        (Hide, Ar) => "إخفاء", (Hide, Fr) => "Masquer", (Hide, _) => "Hide",
        (TimeFor, Ar) => "حان وقت", (TimeFor, Fr) => "C'est l'heure de", (TimeFor, _) => "It is time for",
        (In, Ar) => "بعد", (In, Fr) => "dans", (In, _) => "in",
        (MinShort, Ar) => "د", (MinShort, Fr) => "min", (MinShort, _) => "min",
        (Off, Ar) => "إيقاف", (Off, Fr) => "Non", (Off, _) => "Off",
        (On, Ar) => "تشغيل", (On, Fr) => "Oui", (On, _) => "On",
        (Display, Ar) => "العرض", (Display, Fr) => "Affichage", (Display, _) => "Display",
        (Startup, Ar) => "البدء", (Startup, Fr) => "Démarrage", (Startup, _) => "Startup",
        (Notifications, Ar) => "التنبيهات", (Notifications, Fr) => "Notifications", (Notifications, _) => "Notifications",
        (Location, Ar) => "الموقع", (Location, Fr) => "Position", (Location, _) => "Location",
        (Eco, Ar) => "وضع التوفير نشط", (Eco, Fr) => "Mode économie actif", (Eco, _) => "Low-power mode on",
        (Previous, Ar) => "السابق", (Previous, Fr) => "Précédent", (Previous, _) => "Previous",
        (NextMonth, Ar) => "التالي", (NextMonth, Fr) => "Suivant", (NextMonth, _) => "Next",
        (Sunrise, Ar) => "الشروق", (Sunrise, Fr) => "Lever du soleil", (Sunrise, _) => "Sunrise",
        (FileNone, Ar) => "لم يُختر ملف", (FileNone, Fr) => "Aucun fichier", (FileNone, _) => "No file chosen",
        (Tab, _) => "",
        (Imsak, Ar) => "الإمساك", (Imsak, Fr) => "Imsak", (Imsak, _) => "Imsak",
        (Iftar, Ar) => "الإفطار", (Iftar, Fr) => "Iftar", (Iftar, _) => "Iftar",
        (Suhoor, Ar) => "السحور", (Suhoor, Fr) => "Sahour", (Suhoor, _) => "Suhoor",
        (Ramadan, Ar) => "رمضان", (Ramadan, _) => "Ramadan",
        (RamadanDay, Ar) => "يوم", (RamadanDay, Fr) => "jour", (RamadanDay, _) => "day",
        (Jumua, Ar) => "صلاة الجمعة", (Jumua, Fr) => "Joumou'a", (Jumua, _) => "Jumu'a",
        (JumuaSub, Ar) => "بعد 45 دقيقة · تهيّأ للجمعة", (JumuaSub, Fr) => "dans 45 min · préparez-vous", (JumuaSub, _) => "in 45 min · time to get ready",
        (Kahf, Ar) => "سورة الكهف", (Kahf, Fr) => "Sourate al-Kahf", (Kahf, _) => "Surat al-Kahf",
        (KahfSub, Ar) => "سُنّة يوم الجمعة", (KahfSub, Fr) => "Sunna du vendredi", (KahfSub, _) => "Friday sunnah",
        (MorningAdhkar, Ar) => "أذكار الصباح", (MorningAdhkar, Fr) => "Adhkar du matin", (MorningAdhkar, _) => "Morning adhkar",
        (EveningAdhkar, Ar) => "أذكار المساء", (EveningAdhkar, Fr) => "Adhkar du soir", (EveningAdhkar, _) => "Evening adhkar",
        (AdhkarSub, Ar) => "دقائق للذكر", (AdhkarSub, Fr) => "Quelques minutes de rappel", (AdhkarSub, _) => "A few minutes of remembrance",
        (Tomorrow, Ar) => "غداً", (Tomorrow, Fr) => "Demain", (Tomorrow, _) => "Tomorrow",
        (NextEvent, Ar) => "المناسبة القادمة", (NextEvent, Fr) => "Prochain événement", (NextEvent, _) => "Next event",
        (Days, Ar) => "يوماً", (Days, Fr) => "jours", (Days, _) => "days",
        (Reminders, Ar) => "تذكيرات", (Reminders, Fr) => "Rappels", (Reminders, _) => "Reminders",
        (RamadanMode, Ar) => "وضع رمضان (السحور والإمساك والإفطار)", (RamadanMode, Fr) => "Mode Ramadan (sahour, imsak, iftar)", (RamadanMode, _) => "Ramadan mode (suhoor, imsak, iftar)",
        (ImsakMin, Ar) => "الإمساك قبل الفجر (دقائق)", (ImsakMin, Fr) => "Imsak avant Fajr (min)", (ImsakMin, _) => "Imsak before Fajr (min)",
        (SuhoorMin, Ar) => "تذكير السحور قبل الفجر (دقائق)", (SuhoorMin, Fr) => "Rappel du sahour avant Fajr (min)", (SuhoorMin, _) => "Suhoor reminder before Fajr (min)",
        (FridayRem, Ar) => "الجمعة: الكهف وتذكير الجمعة", (FridayRem, Fr) => "Vendredi : al-Kahf et Joumou'a", (FridayRem, _) => "Friday: al-Kahf and Jumu'a",
        (AdhkarRem, Ar) => "أذكار الصباح والمساء", (AdhkarRem, Fr) => "Adhkar du matin et du soir", (AdhkarRem, _) => "Morning and evening adhkar",
        (EventRem, Ar) => "التذكير بالمناسبات ليلتها", (EventRem, Fr) => "Rappel la veille des événements", (EventRem, _) => "Remind me on the eve of events",
        (Hotkey, Ar) => "اختصار Win+Alt+P لعرض المواقيت", (Hotkey, Fr) => "Raccourci Win+Alt+P pour le panneau", (Hotkey, _) => "Win+Alt+P opens the flyout",
        (Hijri, Ar) => "هجري", (Hijri, Fr) => "Hégire", (Hijri, _) => "Hijri",
        (Event, Ar) => "مناسبة", (Event, Fr) => "Événement", (Event, _) => "Event",
        (Appearance, Ar) => "المظهر والصور", (Appearance, Fr) => "Apparence et images", (Appearance, _) => "Fonts and pictures",
        (ArabicFont, Ar) => "خط العربية", (ArabicFont, Fr) => "Police arabe", (ArabicFont, _) => "Arabic font",
        (LatinFont, Ar) => "خط الأسماء اللاتينية", (LatinFont, Fr) => "Police des noms latins", (LatinFont, _) => "Latin font",
        (LoadFont, Ar) => "تحميل خط من ملف", (LoadFont, Fr) => "Charger une police", (LoadFont, _) => "Load a font file",
        (Picture, Ar) => "صورة الواجهة", (Picture, Fr) => "Image d'en-tête", (Picture, _) => "Header picture",
        (NoPicture, Ar) => "بدون صورة (نقش الزليج)", (NoPicture, Fr) => "Aucune (motif zellige)", (NoPicture, _) => "None (zellige pattern)",
        (DailyPicture, Ar) => "صورة اليوم", (DailyPicture, Fr) => "Image du jour", (DailyPicture, _) => "Picture of the day",
        (PicLock, Ar) => "استخدام الصورة في شاشة القفل", (PicLock, Fr) => "Utiliser l'image sur l'écran de verrouillage", (PicLock, _) => "Use the picture on the lock screen",
        (DefaultFont, Ar) => "الافتراضي", (DefaultFont, Fr) => "Par défaut", (DefaultFont, _) => "Default",
        (Position, Ar) => "الموضع", (Position, Fr) => "Position", (Position, _) => "Position",
        (PlaceAuto, Ar) => "تلقائي", (PlaceAuto, Fr) => "Auto", (PlaceAuto, _) => "Auto",
        (PlaceClock, Ar) => "بجانب الساعة", (PlaceClock, Fr) => "Près de l'horloge", (PlaceClock, _) => "By the clock",
        (PlaceStart, Ar) => "بجانب ابدأ", (PlaceStart, Fr) => "Côté Démarrer", (PlaceStart, _) => "By Start",
        (Shows, Ar) => "يعرض", (Shows, Fr) => "Afficher", (Shows, _) => "Shows",
        (PartLogo, Ar) => "الشعار", (PartLogo, Fr) => "Logo", (PartLogo, _) => "Logo",
        (PartPrayer, Ar) => "الصلاة", (PartPrayer, Fr) => "Prière", (PartPrayer, _) => "Prayer",
        (PartTime, Ar) => "الوقت", (PartTime, Fr) => "Heure", (PartTime, _) => "Time",
        (PartCountdown, Ar) => "العد التنازلي", (PartCountdown, Fr) => "Décompte", (PartCountdown, _) => "Countdown",
        (PartBar, Ar) => "شريط التقدم", (PartBar, Fr) => "Progression", (PartBar, _) => "Progress",
        (PartDate, Ar) => "التاريخ", (PartDate, Fr) => "Date", (PartDate, _) => "Date",
        (PartNext, Ar) => "القادمة", (PartNext, Fr) => "Suivante", (PartNext, _) => "Next",
        (PartTimes, Ar) => "المواقيت", (PartTimes, Fr) => "Horaires", (PartTimes, _) => "Times",
        (Size, Ar) => "الحجم", (Size, Fr) => "Taille", (Size, _) => "Size",
        (Small, Ar) => "صغير", (Small, Fr) => "Petit", (Small, _) => "Small",
        (Medium, Ar) => "متوسط", (Medium, Fr) => "Moyen", (Medium, _) => "Medium",
        (Large, Ar) => "كبير", (Large, Fr) => "Grand", (Large, _) => "Large",
        (Hadith, Ar) => "حديث", (Hadith, Fr) => "Hadith", (Hadith, _) => "Hadith",
        (HadithOfDay, Ar) => "حديث اليوم", (HadithOfDay, Fr) => "Hadith du jour", (HadithOfDay, _) => "Hadith of the day",
        (Nawawi, Ar) => "الأربعون النووية", (Nawawi, Fr) => "Les quarante hadiths d'an-Nawawi", (Nawawi, _) => "Forty Hadith of an-Nawawi",
        (InEnglish, Ar) => "ترجمة إنجليزية", (InEnglish, Fr) => "Traduction anglaise", (InEnglish, _) => "English translation",
        (AdhanCasablanca, Ar) => "أذان · مسجد الحسن الثاني، الدار البيضاء", (AdhanCasablanca, Fr) => "Adhan · Mosquée Hassan II, Casablanca", (AdhanCasablanca, _) => "Adhan · Hassan II Mosque, Casablanca",
        (AdhanFakhri, Ar) => "أذان · صباح فخري", (AdhanFakhri, _) => "Adhan · Sabah Fakhri",
        (AdhanMecca, Ar) => "أذان · المسجد الحرام، مكة المكرمة", (AdhanMecca, Fr) => "Adhan · Masjid al-Haram, La Mecque", (AdhanMecca, _) => "Adhan · Masjid al-Haram, Mecca",
        (AdhanMedina, Ar) => "أذان · المسجد النبوي، المدينة المنورة", (AdhanMedina, Fr) => "Adhan · Mosquée du Prophète, Médine", (AdhanMedina, _) => "Adhan · Prophet's Mosque, Medina",
        (AdhanShalkar, Ar) => "أذان · شالقار، كازاخستان", (AdhanShalkar, Fr) => "Adhan · Chalkar, Kazakhstan", (AdhanShalkar, _) => "Adhan · Shalkar, Kazakhstan",
        (AdhanHistoric, Ar) => "أذان · الحجاز، أواخر القرن التاسع عشر، أسطوانة شمعية", (AdhanHistoric, Fr) => "Adhan · Hedjaz, fin du XIXe siècle, cylindre de cire", (AdhanHistoric, _) => "Adhan · Hijaz, late 1800s, wax cylinder",
        (AdhanAzeez, Ar) => "أذان · عاقب عزيز", (AdhanAzeez, Fr) => "Adhan · Aaqib Azeez", (AdhanAzeez, _) => "Adhan · Aaqib Azeez",
        (AdhanAndrewler, Ar) => "أذان · تسجيل Andrewler", (AdhanAndrewler, Fr) => "Adhan · enregistré par Andrewler", (AdhanAndrewler, _) => "Adhan · recorded by Andrewler",
        (AdhanFajrMalmo, Ar) => "أذان الفجر · مسجد مالمو، السويد", (AdhanFajrMalmo, Fr) => "Adhan du Fajr · mosquée de Malmö, Suède", (AdhanFajrMalmo, _) => "Fajr adhan · Malmö Mosque, Sweden",
        (FajrSound, Ar) => "أذان الفجر", (FajrSound, Fr) => "Adhan du Fajr", (FajrSound, _) => "Fajr adhan",
        (SameAsOthers, Ar) => "مثل باقي الصلوات", (SameAsOthers, Fr) => "Comme les autres prières", (SameAsOthers, _) => "Same as the other prayers",
        (AdhanCalm, Ar) => "أذان · صوت هادئ", (AdhanCalm, Fr) => "Adhan · voix douce", (AdhanCalm, _) => "Adhan · calm voice",
        (QuranFatiha, Ar) => "القرآن · الفاتحة · مشاري العفاسي", (QuranFatiha, Fr) => "Coran · Al-Fatiha · Mishary Alafasy", (QuranFatiha, _) => "Qur'an · Al-Fatiha · Mishary Alafasy",
        (Downloading, Ar) => "جارٍ التنزيل…", (Downloading, Fr) => "Téléchargement…", (Downloading, _) => "Downloading…",
        (Stop, Ar) => "إيقاف", (Stop, Fr) => "Arrêter", (Stop, _) => "Stop",
        (DownloadOnce, Ar) => "يُنزَّل مرة واحدة ثم يعمل دون إنترنت", (DownloadOnce, Fr) => "Téléchargé une fois, puis hors ligne", (DownloadOnce, _) => "Downloaded once, then works offline",
        (OnThisPc, Ar) => "على هذا الحاسوب", (OnThisPc, Fr) => "Sur ce PC", (OnThisPc, _) => "On this PC",
        (BuiltIn, Ar) => "مدمج، بدون تنزيل", (BuiltIn, Fr) => "Intégré, sans téléchargement", (BuiltIn, _) => "Built in, no download",
        (Practice, Ar) => "وِردي", (Practice, Fr) => "Pratique", (Practice, _) => "Practice",
        (Tasbih, Ar) => "التسبيح", (Tasbih, _) => "Tasbih",
        (FreeCount, Ar) => "عدّ حرّ", (FreeCount, Fr) => "Libre", (FreeCount, _) => "Free count",
        (Reset, Ar) => "إعادة", (Reset, Fr) => "Remettre à zéro", (Reset, _) => "Reset",
        (PrayerLog, Ar) => "سجلّ الصلاة", (PrayerLog, Fr) => "Journal des prières", (PrayerLog, _) => "Prayer log",
        (StreakDays, Ar) => "أيام متتالية", (StreakDays, Fr) => "jours d'affilée", (StreakDays, _) => "days in a row",
        (PrayedToday, Ar) => "صلوات اليوم", (PrayedToday, Fr) => "aujourd'hui", (PrayedToday, _) => "prayed today",
        (TasbihHint, Ar) => "انقر على الحلقة أو اضغط مفتاح المسافة", (TasbihHint, Fr) => "Cliquez sur l'anneau ou appuyez sur Espace", (TasbihHint, _) => "Click the ring or press Space",
        (MarkHint, Ar) => "انقر على صلاة في «اليوم» أو على نقطة هنا لتسجيلها", (MarkHint, Fr) => "Cliquez sur une prière dans Aujourd'hui, ou sur un point ici, pour la cocher", (MarkHint, _) => "Click a prayer on Today, or a dot here, to mark it prayed",
        (Done, Ar) => "تقبّل الله", (Done, Fr) => "Terminé", (Done, _) => "Complete",
        (CardSide, Ar) => "موضع البطاقة", (CardSide, Fr) => "Position de la carte", (CardSide, _) => "Card position",
        (Today2, Ar) => "اليوم", (Today2, Fr) => "aujourd'hui", (Today2, _) => "today",
        (LockScreen, Ar) => "شاشة القفل", (LockScreen, Fr) => "Écran de verrouillage", (LockScreen, _) => "Lock screen",
        (LockSync, Ar) => "تحديث البطاقة عند كل صلاة", (LockSync, Fr) => "Mettre à jour à chaque prière", (LockSync, _) => "Update the card at every prayer",
        (LockApply, Ar) => "تطبيق الآن", (LockApply, Fr) => "Appliquer maintenant", (LockApply, _) => "Apply now",
        (LockRestore, Ar) => "استعادة الأصلية", (LockRestore, Fr) => "Restaurer l'original", (LockRestore, _) => "Restore original",
        (LockRight, Ar) => "يمين", (LockRight, Fr) => "Droite", (LockRight, _) => "Right",
        (LockLeft, Ar) => "يسار", (LockLeft, Fr) => "Gauche", (LockLeft, _) => "Left",
        (LockNote, Ar) => "تُوضع البطاقة وسط الشاشة جانباً كي لا تغطي أدوات ويندوز 11 ولا أيقونات الحالة.", (LockNote, Fr) => "La carte est placée au milieu, sur le côté, pour ne pas couvrir le widget météo ni les icônes d'état de Windows 11.", (LockNote, _) => "The card sits mid-screen at the side so it never covers the Windows 11 widget or the status icons.",
        (LockDone, Ar) => "تم تطبيق شاشة القفل", (LockDone, Fr) => "Écran de verrouillage mis à jour", (LockDone, _) => "Lock screen updated",
        (LockFailed, Ar) => "تعذّر تغيير شاشة القفل", (LockFailed, Fr) => "Échec de la mise à jour", (LockFailed, _) => "Could not change the lock screen",
        (LockRestored, Ar) => "تمت استعادة الصورة الأصلية", (LockRestored, Fr) => "Image d'origine rétablie", (LockRestored, _) => "Original image restored",
        (SearchPlaceholder, Ar) => "ابحث عن مدينة…", (SearchPlaceholder, Fr) => "Rechercher une ville…", (SearchPlaceholder, _) => "Search a city…",
    }
}

pub fn prayer(lang: Lang, p: Prayer) -> &'static str {
    if let Some(s) = crate::i18n_extra::prayer(lang, p) { return s; }
    match (lang, p) {
        (Lang::Ar, Prayer::Fajr) => "الفجر", (Lang::Ar, Prayer::Chorouq) => "الشروق", (Lang::Ar, Prayer::Dhuhr) => "الظهر",
        (Lang::Ar, Prayer::Asr) => "العصر", (Lang::Ar, Prayer::Maghrib) => "المغرب", (Lang::Ar, Prayer::Isha) => "العشاء",
        (Lang::Fr, Prayer::Fajr) => "Fajr", (Lang::Fr, Prayer::Chorouq) => "Chourouq", (Lang::Fr, Prayer::Dhuhr) => "Dohr",
        (Lang::Fr, Prayer::Asr) => "Asr", (Lang::Fr, Prayer::Maghrib) => "Maghrib", (Lang::Fr, Prayer::Isha) => "Icha",
        (_, Prayer::Fajr) => "Fajr", (_, Prayer::Chorouq) => "Chorouq", (_, Prayer::Dhuhr) => "Dhuhr",
        (_, Prayer::Asr) => "Asr", (_, Prayer::Maghrib) => "Maghrib", (_, Prayer::Isha) => "Isha",
    }
}

pub fn source(lang: Lang, s: Source) -> &'static str {
    match s { Source::Habous => t(lang, K::SrcHabous), Source::AlAdhan => t(lang, K::SrcAlAdhan), Source::Offline => t(lang, K::SrcOffline) }
}

/// Short weekday for `Date::weekday()` (0 = Monday).
pub fn weekday(lang: Lang, wd: u8) -> &'static str {
    const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const FR: [&str; 7] = ["lun", "mar", "mer", "jeu", "ven", "sam", "dim"];
    const AR: [&str; 7] = ["الإثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"];
    let i = (wd % 7) as usize;
    if let Some(s) = crate::i18n_extra::weekday(lang, i) { return s; }
    match lang { Lang::Ar => AR[i], Lang::Fr => FR[i], _ => EN[i] }
}

pub fn month_name(lang: Lang, m: u8) -> &'static str {
    const EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    const FR: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    const AR: [&str; 12] = ["يناير", "فبراير", "مارس", "أبريل", "ماي", "يونيو", "يوليوز", "غشت", "شتنبر", "أكتوبر", "نونبر", "دجنبر"];
    let i = (m.clamp(1, 12) - 1) as usize;
    if let Some(s) = crate::i18n_extra::month(lang, i) { return s; }
    match lang { Lang::Ar => AR[i], Lang::Fr => FR[i], _ => EN[i] }
}

/// "in 1 h 12 min" in the user's language.
pub fn remaining_phrase(lang: Lang, secs: i64) -> String {
    let s = secs.max(0);
    let (h, m) = (s / 3600, (s % 3600) / 60);
    if let Some(x) = crate::i18n_extra::remaining(lang, h, m) { return x; }
    match lang {
        Lang::Ar => if h > 0 { format!("بعد {h} س {m} د") } else { format!("بعد {m} د") },
        Lang::Fr => if h > 0 { format!("dans {h} h {m} min") } else { format!("dans {m} min") },
        _ => if h > 0 { format!("in {h} h {m} min") } else { format!("in {m} min") },
    }
}
