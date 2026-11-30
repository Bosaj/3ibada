using System.Globalization;
using System.Text;
using Ibada.Core.Models;

namespace Ibada.Core.Catalog;

public static class MoroccoCityCatalog
{
    private static readonly Dictionary<int, int> LegacyAliases = new()
    {
        [303] = 94 // Tahla legacy duplicate code in habous.gov.ma
    };

    public static IReadOnlyList<MoroccoCityEntry> All { get; } =
    [
        // Rabat-Salé-Kénitra (1..13, 312)
        new(1, "الرباط", "Rabat", 34.0209, -6.8416, "Rabat-Salé-Kénitra"),
        new(2, "الخميسات", "Khémisset", 33.8240, -6.0663, "Rabat-Salé-Kénitra"),
        new(3, "تيفلت", "Tiflet", 33.8947, -6.3065, "Rabat-Salé-Kénitra"),
        new(4, "الرماني", "Rommani", 33.5354, -6.6092, "Rabat-Salé-Kénitra"),
        new(5, "والماس", "Oulmès", 33.4272, -6.0014, "Rabat-Salé-Kénitra"),
        new(6, "بوزنيقة", "Bouznika", 33.7894, -7.1597, "Casablanca-Settat"),
        new(7, "القنيطرة", "Kénitra", 34.2610, -6.5802, "Rabat-Salé-Kénitra"),
        new(8, "سيدي قاسم", "Sidi Kacem", 34.2215, -5.7078, "Rabat-Salé-Kénitra"),
        new(9, "سيدي يحيى الغرب", "Sidi Yahya El Gharb", 34.3059, -6.3058, "Rabat-Salé-Kénitra"),
        new(10, "سيدي سليمان", "Sidi Slimane", 34.2648, -5.9260, "Rabat-Salé-Kénitra"),
        new(11, "سوق أربعاء الغرب", "Souk El Arbaa", 34.6868, -5.9994, "Rabat-Salé-Kénitra"),
        new(12, "عرباوة", "Arbaoua", 34.8980, -5.9187, "Rabat-Salé-Kénitra"),
        new(13, "مولاي بوسلهام", "Moulay Bousselham", 34.8786, -6.2933, "Rabat-Salé-Kénitra"),

        // Tanger-Tétouan-Al Hoceïma (14..30)
        new(14, "طنجة", "Tanger", 35.7595, -5.8340, "Tanger-Tétouan-Al Hoceïma"),
        new(15, "تطوان", "Tétouan", 35.5785, -5.3684, "Tanger-Tétouan-Al Hoceïma"),
        new(16, "العرائش", "Larache", 35.1932, -6.1557, "Tanger-Tétouan-Al Hoceïma"),
        new(17, "أصيلة", "Asilah", 35.4652, -6.0342, "Tanger-Tétouan-Al Hoceïma"),
        new(18, "شفشاون", "Chefchaouen", 35.1688, -5.2636, "Tanger-Tétouan-Al Hoceïma"),
        new(19, "مرتيل", "Martil", 35.6166, -5.2752, "Tanger-Tétouan-Al Hoceïma"),
        new(20, "المضيق", "M'diq", 35.6858, -5.3253, "Tanger-Tétouan-Al Hoceïma"),
        new(21, "القصر الكبير", "Ksar El Kébir", 35.0017, -5.9053, "Tanger-Tétouan-Al Hoceïma"),
        new(22, "القصر الصغير", "Ksar Sghir", 35.8430, -5.5570, "Tanger-Tétouan-Al Hoceïma"),
        new(23, "الحسيمة", "Al Hoceïma", 35.2517, -3.9372, "Tanger-Tétouan-Al Hoceïma"),
        new(24, "سبتة", "Sebta (Ceuta)", 35.8894, -5.3213, "Nord"),
        new(25, "الفنيدق", "Fnideq", 35.8491, -5.3540, "Tanger-Tétouan-Al Hoceïma"),
        new(26, "الجبهة", "El Jebha", 35.2090, -4.6640, "Tanger-Tétouan-Al Hoceïma"),
        new(27, "واد لاو", "Oued Laou", 35.4484, -5.0965, "Tanger-Tétouan-Al Hoceïma"),
        new(28, "باب برد", "Bab Berred", 34.9960, -4.9010, "Tanger-Tétouan-Al Hoceïma"),
        new(29, "وزان", "Ouezzane", 34.7958, -5.5785, "Tanger-Tétouan-Al Hoceïma"),
        new(30, "بوسكور", "Bouskour", 35.1400, -4.0500, "Tanger-Tétouan-Al Hoceïma"),

        // Oriental (31..57)
        new(31, "وجدة", "Oujda", 34.6814, -1.9086, "Oriental"),
        new(32, "بركان", "Berkane", 34.9200, -2.3200, "Oriental"),
        new(33, "فكيك", "Figuig", 32.1089, -1.2286, "Oriental"),
        new(34, "بوعرفة", "Bouarfa", 32.5309, -1.9650, "Oriental"),
        new(35, "كرسيف", "Guercif", 34.2257, -3.3536, "Oriental"),
        new(36, "جرادة", "Jerada", 34.3100, -2.1600, "Oriental"),
        new(37, "عين الشعير", "Aïn Chaïr", 32.1980, -2.5170, "Oriental"),
        new(38, "تاوريرت", "Taourirt", 34.4073, -2.8973, "Oriental"),
        new(39, "الناظور", "Nador", 35.1681, -2.9335, "Oriental"),
        new(40, "مليلية", "Melilla", 35.2923, -2.9381, "Oriental"),
        new(41, "دبدو", "Debdou", 33.9850, -3.0430, "Oriental"),
        new(42, "سلوان", "Selouane", 35.0731, -2.9423, "Oriental"),
        new(43, "بني أنصار", "Beni Ansar", 35.2600, -2.9340, "Oriental"),
        new(44, "فرخانة", "Farkhana", 35.2860, -2.9730, "Oriental"),
        new(45, "تالسينت", "Talsint", 32.5290, -3.4490, "Oriental"),
        new(46, "تندرارة", "Tendrara", 33.0450, -2.0010, "Oriental"),
        new(47, "العيون الشرقية", "El Aïoun Sidi Mellouk", 34.5830, -2.5060, "Oriental"),
        new(48, "بني ادرار", "Bni Drar", 34.8690, -1.9700, "Oriental"),
        new(49, "السعيدية", "Saïdia", 35.0820, -2.2290, "Oriental"),
        new(50, "رأس الماء", "Ras El Ma", 35.1360, -2.4230, "Oriental"),
        new(51, "تافوغالت", "Tafoughalt", 34.8120, -2.4060, "Oriental"),
        new(52, "فزوان", "Fezouane", 34.8720, -2.1860, "Oriental"),
        new(53, "أحفير", "Ahfir", 34.9537, -2.1003, "Oriental"),
        new(54, "زايو", "Zaïo", 34.9428, -2.7329, "Oriental"),
        new(55, "دريوش", "Driouch", 34.9780, -3.3880, "Oriental"),
        new(56, "بني تجيت", "Bni Tadjite", 32.2430, -3.4570, "Oriental"),
        new(57, "بوعنان", "Bouanane", 32.0430, -3.0470, "Oriental"),

        // Casablanca-Settat (58..69)
        new(58, "الدار البيضاء", "Casablanca", 33.5731, -7.5898, "Casablanca-Settat"),
        new(59, "المحمدية", "Mohammedia", 33.6861, -7.3829, "Casablanca-Settat"),
        new(60, "بن سليمان", "Benslimane", 33.6125, -7.1211, "Casablanca-Settat"),
        new(61, "سطات", "Settat", 33.0010, -7.6166, "Casablanca-Settat"),
        new(62, "الكارة", "El Gara", 33.2960, -7.2320, "Casablanca-Settat"),
        new(63, "البروج", "El Borouj", 32.5020, -7.1930, "Casablanca-Settat"),
        new(64, "ابن أحمد", "Ben Ahmed", 33.0660, -7.2460, "Casablanca-Settat"),
        new(65, "برشيد", "Berrechid", 33.2655, -7.5875, "Casablanca-Settat"),
        new(66, "الجديدة", "El Jadida", 33.2316, -8.5007, "Casablanca-Settat"),
        new(67, "أزمور", "Azemmour", 33.2878, -8.3422, "Casablanca-Settat"),
        new(68, "سيدي بنور", "Sidi Bennour", 32.6524, -8.4277, "Casablanca-Settat"),
        new(69, "خميس الزمامرة", "Zemamra", 32.6256, -8.7022, "Casablanca-Settat"),

        // Béni Mellal-Khénifra (70..80)
        new(70, "خنيفرة", "Khénifra", 32.9394, -5.6686, "Béni Mellal-Khénifra"),
        new(71, "مولاي بوعزة", "Moulay Bouazza", 33.2370, -6.1710, "Béni Mellal-Khénifra"),
        new(72, "زاوية أحنصال", "Zaouiat Ahansal", 31.8330, -6.1130, "Béni Mellal-Khénifra"),
        new(73, "بني ملال", "Béni Mellal", 32.3373, -6.3498, "Béni Mellal-Khénifra"),
        new(74, "أزيلال", "Azilal", 31.9616, -6.5711, "Béni Mellal-Khénifra"),
        new(75, "الفقيه بنصالح", "Fquih Ben Salah", 32.5009, -6.6877, "Béni Mellal-Khénifra"),
        new(76, "دمنات", "Demnate", 31.7311, -7.0050, "Béni Mellal-Khénifra"),
        new(77, "القصيبة", "El Ksiba", 32.5736, -6.0211, "Béni Mellal-Khénifra"),
        new(78, "قصبة تادلة", "Kasba Tadla", 32.5977, -6.2684, "Béni Mellal-Khénifra"),
        new(79, "خريبكة", "Khouribga", 32.8811, -6.9063, "Béni Mellal-Khénifra"),
        new(80, "وادي زم", "Oued Zem", 32.8627, -6.5736, "Béni Mellal-Khénifra"),

        // Fès-Meknès (81..103)
        new(81, "فاس", "Fès", 34.0331, -5.0003, "Fès-Meknès"),
        new(82, "صفرو", "Sefrou", 33.8305, -4.8353, "Fès-Meknès"),
        new(83, "مولاي يعقوب", "Moulay Yacoub", 34.0878, -5.1811, "Fès-Meknès"),
        new(84, "بولمان", "Boulemane", 33.3625, -4.7303, "Fès-Meknès"),
        new(85, "ميسور", "Missour", 33.0489, -3.9936, "Fès-Meknès"),
        new(86, "رباط الخير", "Ribate El Kheir", 33.8220, -4.4130, "Fès-Meknès"),
        new(87, "المنزل بني يازغة", "El Menzel", 33.8390, -4.5390, "Fès-Meknès"),
        new(88, "إموزار كندر", "Imouzzer Kandar", 33.7317, -5.0111, "Fès-Meknès"),
        new(89, "تازة", "Taza", 34.2133, -4.0103, "Fès-Meknès"),
        new(90, "تاونات", "Taounate", 34.5369, -4.6400, "Fès-Meknès"),
        new(91, "أكنول", "Aknoul", 34.6536, -3.8675, "Fès-Meknès"),
        new(92, "تيزي وسلي", "Tizi Ouasli", 34.7640, -3.7840, "Fès-Meknès"),
        new(93, "بورد", "Boured", 34.7180, -4.0950, "Fès-Meknès"),
        new(94, "تاهلة", "Tahla", 34.0486, -4.4261, "Fès-Meknès"),
        new(95, "تيسة", "Tissa", 34.2870, -4.6680, "Fès-Meknès"),
        new(96, "قرية با محمد", "Karia Ba Mohamed", 34.3690, -5.2090, "Fès-Meknès"),
        new(97, "كتامة", "Ketama (Issaguen)", 34.9160, -4.5780, "Tanger-Tétouan-Al Hoceïma"),
        new(98, "واد أمليل", "Oued Amlil", 34.2000, -4.2800, "Fès-Meknès"),
        new(99, "مكناس", "Meknès", 33.8935, -5.5473, "Fès-Meknès"),
        new(100, "يفرن", "Ifrane", 33.5228, -5.1109, "Fès-Meknès"),
        new(101, "الحاجب", "El Hajeb", 33.6879, -5.3710, "Fès-Meknès"),
        new(102, "زرهون", "Moulay Idriss Zerhoun", 34.0544, -5.5222, "Fès-Meknès"),
        new(103, "آزرو", "Azrou", 33.4344, -5.2213, "Fès-Meknès"),

        // Marrakech-Safi (104..116)
        new(104, "مراكش", "Marrakech", 31.6295, -7.9811, "Marrakech-Safi"),
        new(105, "قلعة السراغنة", "El Kelaâ des Sraghna", 32.0481, -7.4083, "Marrakech-Safi"),
        new(106, "الصويرة", "Essaouira", 31.5085, -9.7595, "Marrakech-Safi"),
        new(107, "شيشاوة", "Chichaoua", 31.5444, -8.7636, "Marrakech-Safi"),
        new(108, "بنجرير", "Benguerir", 32.2359, -7.9538, "Marrakech-Safi"),
        new(109, "الرحامنة", "Rehamna", 32.2400, -7.9500, "Marrakech-Safi"),
        new(110, "تمنار", "Tamanar", 31.0020, -9.6780, "Marrakech-Safi"),
        new(111, "آسفي", "Safi", 32.2994, -9.2372, "Marrakech-Safi"),
        new(112, "الوليدية", "Oualidia", 32.7337, -9.0306, "Casablanca-Settat"),
        new(113, "اليوسفية", "Youssoufia", 32.2463, -8.5294, "Marrakech-Safi"),
        new(114, "تسلطانت", "Tassoultante", 31.5450, -7.9690, "Marrakech-Safi"),
        new(115, "تامصلوحت", "Tameslohte", 31.4980, -8.0980, "Marrakech-Safi"),
        new(116, "قطارة", "Kettara", 31.8630, -8.1750, "Marrakech-Safi"),

        // Souss-Massa (117..127)
        new(117, "أكادير", "Agadir", 30.4278, -9.5981, "Souss-Massa"),
        new(118, "تارودانت", "Taroudant", 30.4703, -8.8770, "Souss-Massa"),
        new(119, "تزنيت", "Tiznit", 29.6974, -9.7316, "Souss-Massa"),
        new(120, "إغرم", "Igherm", 30.0920, -8.4630, "Souss-Massa"),
        new(121, "تالوين", "Taliouine", 30.5292, -7.9125, "Souss-Massa"),
        new(122, "تافراوت", "Tafraout", 29.7219, -8.9747, "Souss-Massa"),
        new(123, "طاطا", "Tata", 29.7469, -7.9725, "Souss-Massa"),
        new(124, "أقا", "Akka", 29.3930, -8.2580, "Souss-Massa"),
        new(125, "فم لحصن", "Fam El Hisn", 29.0180, -8.8870, "Souss-Massa"),
        new(126, "بويكرة", "Biougra", 30.2144, -9.3708, "Souss-Massa"),
        new(127, "أولاد تايمة", "Oulad Teïma", 30.3947, -9.2090, "Souss-Massa"),

        // Drâa-Tafilalet (128..147)
        new(128, "الرشيدية", "Errachidia", 31.9314, -4.4266, "Drâa-Tafilalet"),
        new(129, "الريصاني", "Rissani", 31.2842, -4.2689, "Drâa-Tafilalet"),
        new(130, "أرفود", "Erfoud", 31.4361, -4.2328, "Drâa-Tafilalet"),
        new(131, "تنديت", "Tandit", 33.1780, -3.8640, "Fès-Meknès"),
        new(132, "كلميمة", "Goulmima", 31.6917, -4.9592, "Drâa-Tafilalet"),
        new(133, "إملشيل", "Imilchil", 32.1531, -5.6250, "Drâa-Tafilalet"),
        new(134, "تنجداد", "Tinejdad", 31.5150, -5.0260, "Drâa-Tafilalet"),
        new(135, "الريش", "Er-Rich", 32.2689, -4.4956, "Drâa-Tafilalet"),
        new(136, "ميدلت", "Midelt", 32.6852, -4.7451, "Drâa-Tafilalet"),
        new(137, "زاكورة", "Zagora", 30.3324, -5.8384, "Drâa-Tafilalet"),
        new(138, "ورزازات", "Ouarzazate", 30.9189, -6.8934, "Drâa-Tafilalet"),
        new(139, "تنغير", "Tinghir", 31.5147, -5.5328, "Drâa-Tafilalet"),
        new(140, "هسكورة", "Skoura", 31.0631, -6.5556, "Drâa-Tafilalet"),
        new(141, "قلعة مكونة", "Kelaat M'Gouna", 31.2450, -6.1328, "Drâa-Tafilalet"),
        new(142, "أكدز", "Agdz", 30.6983, -6.4469, "Drâa-Tafilalet"),
        new(143, "بومالن دادس", "Boumalne Dadès", 31.3725, -5.9892, "Drâa-Tafilalet"),
        new(144, "النيف", "Alnif", 31.1161, -5.1711, "Drâa-Tafilalet"),
        new(145, "أسول", "Assoul", 31.9440, -5.2090, "Drâa-Tafilalet"),
        new(146, "أمسمرير", "M'Semrir", 31.7030, -5.8150, "Drâa-Tafilalet"),
        new(147, "تازارين", "Tazarine", 30.7810, -5.5680, "Drâa-Tafilalet"),

        // Guelmim-Oued Noun (148..155)
        new(148, "سيدي إفني", "Sidi Ifni", 29.3797, -10.1730, "Guelmim-Oued Noun"),
        new(149, "كلميم", "Guelmim", 28.9870, -10.0574, "Guelmim-Oued Noun"),
        new(150, "أسا", "Assa", 28.6083, -9.4292, "Guelmim-Oued Noun"),
        new(151, "الزاك", "Zag", 28.0190, -9.2930, "Guelmim-Oued Noun"),
        new(152, "طانطان", "Tan-Tan", 28.4380, -11.1032, "Guelmim-Oued Noun"),
        new(153, "بويزكارن", "Bouizakarne", 29.1869, -9.7131, "Guelmim-Oued Noun"),
        new(154, "المحبس", "Al Mahbes", 27.4160, -9.0510, "Guelmim-Oued Noun"),
        new(155, "لمسيد", "Lamsid", 28.3100, -10.7500, "Guelmim-Oued Noun"),

        // Laâyoune-Sakia El Hamra & Dakhla-Oued Ed-Dahab (156..169)
        new(156, "العيون", "Laâyoune", 27.1536, -13.2033, "Laâyoune-Sakia El Hamra"),
        new(157, "السمارة", "Es-Semara", 26.7384, -11.6719, "Laâyoune-Sakia El Hamra"),
        new(158, "بوجدور", "Boujdour", 26.1257, -14.4842, "Laâyoune-Sakia El Hamra"),
        new(159, "طرفاية", "Tarfaya", 27.9392, -12.9261, "Laâyoune-Sakia El Hamra"),
        new(160, "تفاريتي", "Tifariti", 26.1580, -10.5670, "Laâyoune-Sakia El Hamra"),
        new(161, "بوكراع", "Bou Craa", 26.3220, -12.8490, "Laâyoune-Sakia El Hamra"),
        new(162, "كلتة زمور", "Guelta Zemmur", 25.1430, -12.3710, "Laâyoune-Sakia El Hamra"),
        new(163, "أمكالة", "Amgala", 26.4470, -11.5120, "Laâyoune-Sakia El Hamra"),
        new(164, "أخفنير", "Akhfennir", 28.0950, -12.0510, "Laâyoune-Sakia El Hamra"),
        new(165, "الداخلة", "Dakhla", 23.6848, -15.9580, "Dakhla-Oued Ed-Dahab"),
        new(166, "الكويرة", "Lagouira", 20.8333, -17.0917, "Dakhla-Oued Ed-Dahab"),
        new(167, "أوسرد", "Aousserd", 22.5530, -14.3310, "Dakhla-Oued Ed-Dahab"),
        new(168, "بئر كندوز", "Bir Gandouz", 21.6080, -16.4730, "Dakhla-Oued Ed-Dahab"),
        new(169, "بئر أنزاران", "Bir Anzarane", 23.8920, -14.5360, "Dakhla-Oued Ed-Dahab"),

        // Extended Communes & Mountain Localities (301..322)
        new(301, "خميس سيدي عبد الجليل", "Khemis Sidi Abdeljalil", 34.0720, -4.5390, "Fès-Meknès"),
        new(302, "أولاد عياد", "Oulad Ayad", 32.2010, -6.8050, "Béni Mellal-Khénifra"),
        new(304, "مطماطة", "Matmata", 34.1010, -4.5520, "Fès-Meknès"),
        new(305, "إيمنتانوت", "Imintanoute", 31.1714, -8.8492, "Marrakech-Safi"),
        new(306, "سيدي غانم", "Sidi Ghanem", 31.2610, -8.6850, "Marrakech-Safi"),
        new(307, "تفنتان", "Tafingoult", 30.7780, -8.3870, "Souss-Massa"),
        new(308, "آيت القاق", "Aït Lekak", 31.0890, -7.8520, "Marrakech-Safi"),
        new(309, "أكدال أملشيل", "Agoudal Imilchil", 32.0250, -5.4950, "Drâa-Tafilalet"),
        new(310, "اكودال املشيل ميدلت", "Agoudal Midelt", 32.0300, -5.4900, "Drâa-Tafilalet"),
        new(311, "أكايوار", "Agaiouar", 31.3090, -7.8120, "Marrakech-Safi"),
        new(312, "عين العودة", "Aïn El Aouda", 33.8111, -6.7922, "Rabat-Salé-Kénitra"),
        new(313, "أسكين", "Askine", 30.6500, -8.1200, "Souss-Massa"),
        new(314, "آيت ورير", "Aït Ourir", 31.5644, -7.6628, "Marrakech-Safi"),
        new(315, "زاوية مولاي ابراهيم", "Moulay Brahim", 31.2869, -7.9658, "Marrakech-Safi"),
        new(316, "تولكولت", "Toulgoult", 31.1200, -8.5600, "Marrakech-Safi"),
        new(317, "إيكس", "Ikiss", 31.1800, -7.8800, "Marrakech-Safi"),
        new(318, "كرس", "Kers", 32.4200, -4.9500, "Drâa-Tafilalet"),
        new(319, "تيسنت", "Tissint", 29.9020, -7.3160, "Souss-Massa"),
        new(320, "فم زكيد", "Foum Zguid", 30.0819, -6.8769, "Souss-Massa"),
        new(322, "إيمين ثلاث", "Imin Tlat", 31.3400, -9.2300, "Marrakech-Safi"),
        new(321, "قصر إيش", "Ksar Ich", 32.5120, -1.0030, "Oriental")
    ];

    public static MoroccoCityEntry? GetByCode(int code)
    {
        if (LegacyAliases.TryGetValue(code, out var mapped))
            code = mapped;
        return All.FirstOrDefault(c => c.HabousCode == code);
    }

    public static LocationProfile ToLocationProfile(MoroccoCityEntry city) => new()
    {
        IsMoroccoOfficial = true,
        HabousCode = city.HabousCode,
        CityName = city.NameLatn,
        CityNameAr = city.NameAr,
        CountryName = "Morocco",
        Latitude = city.Latitude,
        Longitude = city.Longitude,
        UtcOffsetMinutes = 0,
        TimeZoneId = "Morocco Standard Time",
        Method = CalculationMethodKind.MoroccoHabous,
        AsrSchool = AsrJuristicSchool.Standard
    };

    public static IReadOnlyList<MoroccoCityEntry> Search(string? query)
    {
        if (string.IsNullOrWhiteSpace(query))
            return All;

        var norm = NormalizeSearchToken(query);
        if (norm.Length == 0)
            return All;

        return All
            .Select(city =>
            {
                var ar = NormalizeSearchToken(city.NameAr);
                var latn = NormalizeSearchToken(city.NameLatn);
                var region = NormalizeSearchToken(city.Region);

                int score = int.MaxValue;
                if (latn == norm || ar == norm) score = 0;
                else if (latn.StartsWith(norm, StringComparison.Ordinal) || ar.StartsWith(norm, StringComparison.Ordinal)) score = 1;
                else if (latn.Contains(norm, StringComparison.Ordinal) || ar.Contains(norm, StringComparison.Ordinal)) score = 2;
                else if (region.Contains(norm, StringComparison.Ordinal)) score = 3;

                return (city, score);
            })
            .Where(x => x.score < int.MaxValue)
            .OrderBy(x => x.score)
            .ThenBy(x => x.city.HabousCode)
            .Select(x => x.city)
            .ToList();
    }

    public static string NormalizeSearchToken(string input)
    {
        var formD = input.Trim().Normalize(NormalizationForm.FormD);
        var sb = new StringBuilder(formD.Length);

        foreach (var ch in formD)
        {
            var cat = CharUnicodeInfo.GetUnicodeCategory(ch);
            if (cat == UnicodeCategory.NonSpacingMark)
                continue;

            var c = char.ToLowerInvariant(ch) switch
            {
                'أ' or 'إ' or 'آ' or 'ٱ' => 'ا',
                'ة' => 'ه',
                'ى' => 'ي',
                'ؤ' => 'و',
                'ئ' => 'ي',
                '-' or '\'' or '’' or ' ' or '_' => '\0',
                var other => other
            };

            if (c != '\0')
                sb.Append(c);
        }

        return sb.ToString();
    }
}
