import Foundation

/// English / Français / العربية. Digits stay Latin, as on Moroccan timetables.
public enum Strings {
    public enum K {
        case next, today, month, qibla, place, settings, timeFor, inWord, minShort, imsak, iftar, suhoor, ramadan, day,
             jumua, jumuaSub, kahf, kahfSub, morningAdhkar, eveningAdhkar, adhkarSub, tomorrow, todayWord, nextEvent, days,
             bearing, distance, sourceHabous, sourceAlAdhan, sourceOffline, language, timeFormat, alerts, reminder, reminders,
             ramadanMode, imsakMin, suhoorMin, friday, adhkar, events, adhanSound, useLocation, searchCity, official, worldwide,
             method, asrSchool, standard, hanafi, adjust, hijri, faceKaaba, notifications, about
    }

    public static func t(_ k: K, _ l: Lang) -> String {
        switch l {
        case .ar: ar(k)
        case .fr: fr(k)
        case .en: en(k)
        }
    }

    public static func prayer(_ p: Prayer, _ l: Lang) -> String {
        switch (p, l) {
        case (.fajr, .ar): "الفجر"
        case (.chorouq, .ar): "الشروق"
        case (.dhuhr, .ar): "الظهر"
        case (.asr, .ar): "العصر"
        case (.maghrib, .ar): "المغرب"
        case (.isha, .ar): "العشاء"
        case (.chorouq, .fr): "Chourouq"
        case (.dhuhr, .fr): "Dohr"
        case (.isha, .fr): "Icha"
        case (.fajr, _): "Fajr"
        case (.chorouq, _): "Chorouq"
        case (.dhuhr, _): "Dhuhr"
        case (.asr, _): "Asr"
        case (.maghrib, _): "Maghrib"
        case (.isha, _): "Isha"
        }
    }

    public static func remaining(_ secs: TimeInterval, _ l: Lang) -> String {
        let s = max(0, Int(secs)), h = s / 3600, m = (s % 3600) / 60
        switch l {
        case .ar: return h > 0 ? "بعد \(h) س \(m) د" : "بعد \(m) د"
        case .fr: return h > 0 ? "dans \(h) h \(m) min" : "dans \(m) min"
        case .en: return h > 0 ? "in \(h) h \(m) min" : "in \(m) min"
        }
    }

    static func en(_ k: K) -> String {
        switch k {
        case .next: "Next prayer"; case .today: "Today"; case .month: "Month"; case .qibla: "Qibla"; case .place: "Place"
        case .settings: "Settings"; case .timeFor: "It is time for"; case .inWord: "in"; case .minShort: "min"
        case .imsak: "Imsak"; case .iftar: "Iftar"; case .suhoor: "Suhoor"; case .ramadan: "Ramadan"; case .day: "day"
        case .jumua: "Jumu'a"; case .jumuaSub: "in 45 min · time to get ready"; case .kahf: "Surat al-Kahf"; case .kahfSub: "Friday sunnah"
        case .morningAdhkar: "Morning adhkar"; case .eveningAdhkar: "Evening adhkar"; case .adhkarSub: "A few minutes of remembrance"
        case .tomorrow: "Tomorrow"; case .todayWord: "today"; case .nextEvent: "Next event"; case .days: "days"
        case .bearing: "Bearing"; case .distance: "Distance"; case .sourceHabous: "Ministry of Habous · official"
        case .sourceAlAdhan: "AlAdhan · worldwide"; case .sourceOffline: "Offline astronomical calculation"
        case .language: "Language"; case .timeFormat: "24-hour clock"; case .alerts: "Alert per prayer"
        case .reminder: "Reminder before prayer (min)"; case .reminders: "Reminders"; case .ramadanMode: "Ramadan mode"
        case .imsakMin: "Imsak before Fajr (min)"; case .suhoorMin: "Suhoor reminder before Fajr (min)"
        case .friday: "Friday: al-Kahf and Jumu'a"; case .adhkar: "Morning and evening adhkar"; case .events: "Remind me on the eve of events"
        case .adhanSound: "Adhan sound"; case .useLocation: "Use my location"; case .searchCity: "Search a city"
        case .official: "Official cities (Morocco)"; case .worldwide: "Worldwide"; case .method: "Calculation method"
        case .asrSchool: "Asr school"; case .standard: "Standard"; case .hanafi: "Hanafi"; case .adjust: "Minute adjustment"
        case .hijri: "Hijri"; case .faceKaaba: "Turn until the marker is at the top"; case .notifications: "Notifications"; case .about: "About"
        }
    }

    static func fr(_ k: K) -> String {
        switch k {
        case .next: "Prochaine prière"; case .today: "Aujourd'hui"; case .month: "Mois"; case .qibla: "Qibla"; case .place: "Lieu"
        case .settings: "Réglages"; case .timeFor: "C'est l'heure de"; case .inWord: "dans"; case .minShort: "min"
        case .imsak: "Imsak"; case .iftar: "Iftar"; case .suhoor: "Sahour"; case .ramadan: "Ramadan"; case .day: "jour"
        case .jumua: "Joumou'a"; case .jumuaSub: "dans 45 min · préparez-vous"; case .kahf: "Sourate al-Kahf"; case .kahfSub: "Sunna du vendredi"
        case .morningAdhkar: "Adhkar du matin"; case .eveningAdhkar: "Adhkar du soir"; case .adhkarSub: "Quelques minutes de rappel"
        case .tomorrow: "Demain"; case .todayWord: "aujourd'hui"; case .nextEvent: "Prochain événement"; case .days: "jours"
        case .bearing: "Cap"; case .distance: "Distance"; case .sourceHabous: "Ministère des Habous · officiel"
        case .sourceAlAdhan: "AlAdhan · horaires mondiaux"; case .sourceOffline: "Calcul astronomique hors ligne"
        case .language: "Langue"; case .timeFormat: "Format 24 h"; case .alerts: "Alertes par prière"
        case .reminder: "Rappel avant la prière (min)"; case .reminders: "Rappels"; case .ramadanMode: "Mode Ramadan"
        case .imsakMin: "Imsak avant Fajr (min)"; case .suhoorMin: "Rappel du sahour avant Fajr (min)"
        case .friday: "Vendredi : al-Kahf et Joumou'a"; case .adhkar: "Adhkar du matin et du soir"; case .events: "Rappel la veille des événements"
        case .adhanSound: "Son de l'adhan"; case .useLocation: "Utiliser ma position"; case .searchCity: "Rechercher une ville"
        case .official: "Villes officielles (Maroc)"; case .worldwide: "Dans le monde"; case .method: "Méthode de calcul"
        case .asrSchool: "École pour l'Asr"; case .standard: "Standard"; case .hanafi: "Hanafite"; case .adjust: "Ajustement (min)"
        case .hijri: "Hégire"; case .faceKaaba: "Tournez jusqu'à placer le repère en haut"; case .notifications: "Notifications"; case .about: "À propos"
        }
    }

    static func ar(_ k: K) -> String {
        switch k {
        case .next: "الصلاة القادمة"; case .today: "اليوم"; case .month: "الشهر"; case .qibla: "القبلة"; case .place: "المدينة"
        case .settings: "الإعدادات"; case .timeFor: "حان وقت"; case .inWord: "بعد"; case .minShort: "د"
        case .imsak: "الإمساك"; case .iftar: "الإفطار"; case .suhoor: "السحور"; case .ramadan: "رمضان"; case .day: "يوم"
        case .jumua: "صلاة الجمعة"; case .jumuaSub: "بعد 45 دقيقة · تهيّأ للجمعة"; case .kahf: "سورة الكهف"; case .kahfSub: "سُنّة يوم الجمعة"
        case .morningAdhkar: "أذكار الصباح"; case .eveningAdhkar: "أذكار المساء"; case .adhkarSub: "دقائق للذكر"
        case .tomorrow: "غداً"; case .todayWord: "اليوم"; case .nextEvent: "المناسبة القادمة"; case .days: "يوماً"
        case .bearing: "الاتجاه"; case .distance: "المسافة"; case .sourceHabous: "وزارة الأوقاف والشؤون الإسلامية"
        case .sourceAlAdhan: "AlAdhan · مواقيت عالمية"; case .sourceOffline: "حساب فلكي بدون إنترنت"
        case .language: "اللغة"; case .timeFormat: "نظام 24 ساعة"; case .alerts: "تنبيهات الصلوات"
        case .reminder: "تنبيه قبل الصلاة (دقائق)"; case .reminders: "تذكيرات"; case .ramadanMode: "وضع رمضان"
        case .imsakMin: "الإمساك قبل الفجر (دقائق)"; case .suhoorMin: "تذكير السحور قبل الفجر (دقائق)"
        case .friday: "الجمعة: الكهف وتذكير الجمعة"; case .adhkar: "أذكار الصباح والمساء"; case .events: "التذكير بالمناسبات ليلتها"
        case .adhanSound: "صوت الأذان"; case .useLocation: "استخدام موقعي"; case .searchCity: "ابحث عن مدينة"
        case .official: "مدن رسمية (المغرب)"; case .worldwide: "حول العالم"; case .method: "طريقة الحساب"
        case .asrSchool: "مذهب العصر"; case .standard: "الجمهور"; case .hanafi: "حنفي"; case .adjust: "تعديل الدقائق"
        case .hijri: "هجري"; case .faceKaaba: "استدر حتى تصبح العلامة في الأعلى"; case .notifications: "الإشعارات"; case .about: "حول"
        }
    }
}
