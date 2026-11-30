using System.ComponentModel;
using System.Globalization;
using System.IO;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Ibada.App.Services;
using Ibada.Core.Catalog;
using Ibada.Core.Models;
using Ibada.Core.Providers;
using Ibada.Core.Services;
using Microsoft.Win32;
using FluentWindow = Wpf.Ui.Controls.FluentWindow;

namespace Ibada.App.Windows;

public partial class MainWindow : FluentWindow
{
    private readonly AppCoordinator _coordinator;
    private readonly Action _onTaskbarVisibilityChanged;
    private readonly Action _onDesktopVisibilityChanged;
    private readonly Action _onFullExitRequested;

    private bool _allowRealClose;
    private bool _suppressUiEvents;
    private int _calendarYear;
    private int _calendarMonth;
    private CancellationTokenSource? _worldSearchCts;

    public MainWindow(
        AppCoordinator coordinator,
        Action onTaskbarVisibilityChanged,
        Action onDesktopVisibilityChanged,
        Action onFullExitRequested)
    {
        InitializeComponent();
        _coordinator = coordinator;
        _onTaskbarVisibilityChanged = onTaskbarVisibilityChanged;
        _onDesktopVisibilityChanged = onDesktopVisibilityChanged;
        _onFullExitRequested = onFullExitRequested;

        var now = _coordinator.GetLocationNow();
        _calendarYear = now.Year;
        _calendarMonth = now.Month;

        PopulateMethodCombo();
        SyncControlsFromSettings();

        Loaded += async (_, _) =>
        {
            RefreshDashboard();
            await PopulateCityListAsync("");
            await LoadMonthlyCalendarAsync();
            RefreshLockScreenPreview();
        };

        _coordinator.StateUpdated += RefreshDashboard;
        _coordinator.ThemeOrLanguageChanged += () =>
        {
            RefreshDashboard();
            RefreshLockScreenPreview();
        };
    }

    public void SelectTab(int index)
    {
        var radios = new[] { NavTodayRadio, NavLocationRadio, NavCalendarRadio, NavWidgetsRadio };
        if (index >= 0 && index < radios.Length) radios[index].IsChecked = true;
    }

    public void ForceClose()
    {
        _allowRealClose = true;
        Close();
    }

    protected override void OnClosing(CancelEventArgs e)
    {
        if (!_allowRealClose)
        {
            e.Cancel = true;
            Hide();
            _coordinator.SetInteractiveSurfaceVisible(false);
            return;
        }
        base.OnClosing(e);
    }

    private void PopulateMethodCombo()
    {
        (CalculationMethodKind Kind, string Label)[] methods =
        [
            (CalculationMethodKind.MoroccoHabous, "21 — Morocco: Ministry of Habous & Islamic Affairs (Salaat First)"),
            (CalculationMethodKind.MuslimWorldLeague, "3 — Muslim World League (MWL)"),
            (CalculationMethodKind.UoifFrance, "12 — UOIF / Musulmans de France (12°)"),
            (CalculationMethodKind.Isna, "2 — ISNA (North America)"),
            (CalculationMethodKind.UmmAlQura, "4 — Umm Al-Qura University, Makkah"),
            (CalculationMethodKind.DiyanetTurkey, "13 — Diyanet İşleri Başkanlığı, Turkey"),
            (CalculationMethodKind.Egyptian, "5 — Egyptian General Authority of Survey"),
            (CalculationMethodKind.Dubai, "16 — Dubai / UAE"),
            (CalculationMethodKind.Qatar, "10 — Qatar"),
            (CalculationMethodKind.Kuwait, "9 — Kuwait"),
            (CalculationMethodKind.Karachi, "1 — University of Islamic Sciences, Karachi"),
            (CalculationMethodKind.SingaporeMuis, "11 — MUIS Singapore / SE Asia"),
            (CalculationMethodKind.MoonsightingCommittee, "15 — Moonsighting Committee Worldwide")
        ];

        MethodComboBox.Items.Clear();
        foreach (var (kind, label) in methods)
        {
            MethodComboBox.Items.Add(new ComboBoxItem { Content = label, Tag = kind });
        }
    }

    private void SyncControlsFromSettings()
    {
        _suppressUiEvents = true;
        var s = _coordinator.Settings;

        LangCycleBtn.Content = s.Language.ToUpperInvariant();
        ThemeToggleBtn.Content = s.Theme == AppThemeKind.ZelligeObsidian ? "\uE706" : "\uE708";

        QuickTaskbarCheck.IsChecked = s.TaskbarWidgetEnabled;
        QuickDesktopCheck.IsChecked = s.DesktopWidgetEnabled;
        QuickLockScreenCheck.IsChecked = s.LockScreenWidgetEnabled;

        SettingsTaskbarCheck.IsChecked = s.TaskbarWidgetEnabled;
        SettingsTaskbarCompactCheck.IsChecked = s.TaskbarCompactMode;
        TaskbarOffsetSlider.Value = s.TaskbarRightOffsetPx;
        TaskbarOffsetLabel.Text = $"Horizontal Offset from System Tray: {s.TaskbarRightOffsetPx} px (or Shift+Drag pill)";

        SettingsDesktopCheck.IsChecked = s.DesktopWidgetEnabled;
        SettingsDesktopLockCheck.IsChecked = s.DesktopWidgetLocked;
        DesktopOpacitySlider.Value = s.DesktopWidgetOpacity;
        DesktopOpacityLabel.Text = $"Desktop Card Opacity: {(int)Math.Round(s.DesktopWidgetOpacity * 100)}%";

        AutoLockScreenCheck.IsChecked = s.LockScreenWidgetEnabled;
        LockBottomRightRadio.IsChecked = s.LockScreenPlacement == LockScreenPlacement.BottomRight;
        LockBottomCenterRadio.IsChecked = s.LockScreenPlacement == LockScreenPlacement.BottomCenter;

        ModeMoroccoRadio.IsChecked = s.Location.IsMoroccoOfficial;
        ModeWorldRadio.IsChecked = !s.Location.IsMoroccoOfficial;

        foreach (ComboBoxItem item in MethodComboBox.Items)
        {
            if (item.Tag is CalculationMethodKind k && k == s.Location.Method)
            {
                MethodComboBox.SelectedItem = item;
                break;
            }
        }

        AsrSchoolComboBox.SelectedIndex = s.Location.AsrSchool == AsrJuristicSchool.Hanafi ? 1 : 0;
        SoundModeComboBox.SelectedIndex = (int)s.SoundMode;

        for (int i = 0; i < PreReminderComboBox.Items.Count; i++)
        {
            if (PreReminderComboBox.Items[i] is ComboBoxItem cbi &&
                int.TryParse(cbi.Tag?.ToString(), out int m) && m == s.PrePrayerReminderMinutes)
            {
                PreReminderComboBox.SelectedIndex = i;
                break;
            }
        }

        AutoStartWindowsCheck.IsChecked = StartupRegistryService.IsEnabled();
        _suppressUiEvents = false;
    }

    public void RefreshDashboard()
    {
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(RefreshDashboard);
            return;
        }

        var s = _coordinator.Settings;
        var today = _coordinator.TodaySchedule;
        var snap = _coordinator.Snapshot;
        var qibla = _coordinator.Qibla;
        string lang = s.Language;

        FlowDirection = LocalizationService.IsRtl(lang) ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;

        NavTodayRadio.Content = LocalizationService.Get("TabDashboard", lang);
        NavLocationRadio.Content = LocalizationService.Get("TabLocation", lang);
        NavCalendarRadio.Content = LocalizationService.Get("TabCalendar", lang);
        NavWidgetsRadio.Content = LocalizationService.Get("TabWidgets", lang);

        string cityDisp = LocalizationService.CityDisplay(s.Location, lang);
        string srcDisp = LocalizationService.SourceBadge(today.Source, lang);
        HeaderSubtitleText.Text = cityDisp;
        FooterSourceText.Text = srcDisp;

        StudioNextEyebrow.Text = $"{LocalizationService.Get("NextPrayer", lang)}";
        StudioHijriBadgeText.Text = LocalizationService.IsRtl(lang) ? today.Hijri.FormatArabic() : today.Hijri.FormatLatin();
        StudioNextPrayerTitle.Text = LocalizationService.PrayerName(snap.NextPrayer, lang);
        StudioNextPrayerTimeSub.Text = $"{LocalizationService.FormatTime(snap.NextPrayerTime, s.Use24HourFormat)} · {cityDisp}";
        StudioBigCountdownText.Text = PrayerCountdownEngine.FormatCountdown(snap.Remaining, includeSeconds: true).TrimStart('-');
        StudioRemainingCaption.Text = LocalizationService.Get("Remaining", lang);
        StudioHeroProgressBar.Width = Math.Max(12.0, 480.0 * snap.ProgressRatio);

        ScheduleGregorianText.Text = today.Date.ToDateTime(TimeOnly.MinValue).ToString("dddd, d MMMM yyyy", CultureInfo.InvariantCulture);

        QiblaHeaderTitle.Text = LocalizationService.Get("QiblaTitle", lang);
        QiblaBearingBadge.Text = $"{qibla.BearingDegrees:F1}° {qibla.CardinalDirection}";
        QiblaNeedleRotate.Angle = qibla.BearingDegrees;
        QiblaDistanceText.Text = $"{qibla.DistanceKm:N0} km → Al-Masjid Al-Haram (Makkah)";

        ActiveCitySummaryTitle.Text = $"{s.Location.CityName} · {s.Location.CityNameAr}";
        ActiveCoordsText.Text = $"{s.Location.Latitude:F4}°, {s.Location.Longitude:F4}° · {s.Location.CountryName}";
        ActiveDataSourceText.Text = srcDisp;

        EcoTelemetryText.Text = $"{_coordinator.GetWorkingSetMegabytes():F0} MB · {_coordinator.ActiveTimerModeLabel}";

        RenderDailyRows(today, snap, s, lang);
    }

    private void RenderDailyRows(DailyPrayerSchedule today, PrayerCountdownSnapshot snap, AppSettings s, string lang)
    {
        StudioScheduleRowsPanel.Children.Clear();
        PrayerKind[] prayers = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];

        var emerald = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];
        var emeraldSoft = (Brush)Application.Current.Resources["AccentEmeraldSoftBrush"];
        var subtleBg = (Brush)Application.Current.Resources["SubtleSurfaceBrush"];
        var borderBrush = (Brush)Application.Current.Resources["InnerCardBorderBrush"];
        var primaryText = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var secondaryText = (Brush)Application.Current.Resources["SecondaryTextBrush"];
        var mutedText = (Brush)Application.Current.Resources["MutedTextBrush"];
        var monoFont = (FontFamily)Application.Current.Resources["MonoFont"];

        foreach (var kind in prayers)
        {
            bool isNext = kind == snap.NextPrayer;
            int currentOffset = GetOffsetForPrayer(s.Location.MinuteOffsets, kind);
            bool alertOn = s.EnabledAlerts.TryGetValue(kind, out bool en) ? en : kind != PrayerKind.Chorouq;

            var card = new Border
            {
                CornerRadius = new CornerRadius(12),
                Padding = new Thickness(14, 9, 14, 9),
                Margin = new Thickness(0, 0, 0, 6),
                Background = isNext ? emeraldSoft : subtleBg,
                BorderBrush = isNext ? emerald : borderBrush,
                BorderThickness = new Thickness(1)
            };

            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var leftStack = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            leftStack.Children.Add(new TextBlock
            {
                Text = isNext ? $"{LocalizationService.PrayerName(kind, lang)}" : LocalizationService.PrayerName(kind, lang),
                Foreground = isNext ? emerald : primaryText,
                FontWeight = isNext ? FontWeights.Bold : FontWeights.SemiBold,
                FontSize = 14,
                VerticalAlignment = VerticalAlignment.Center
            });

            if (currentOffset != 0)
            {
                leftStack.Children.Add(new TextBlock
                {
                    Text = $"  ({(currentOffset > 0 ? "+" : "")}{currentOffset}m)",
                    Foreground = mutedText,
                    FontFamily = monoFont,
                    FontSize = 11,
                    VerticalAlignment = VerticalAlignment.Center
                });
            }

            // Fine-tune -1m / +1m buttons
            var offsetPanel = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 12, 0) };
            var minusBtn = new Button { Content = "−", Style = (Style)Application.Current.Resources["SubtlePillButtonStyle"], Padding = new Thickness(8, 2, 8, 2), FontSize = 11, Margin = new Thickness(0, 0, 4, 0), ToolTip = "-1 minute offset" };
            var plusBtn = new Button { Content = "+", Style = (Style)Application.Current.Resources["SubtlePillButtonStyle"], Padding = new Thickness(8, 2, 8, 2), FontSize = 11, ToolTip = "+1 minute offset" };
            minusBtn.Click += async (_, _) => await AdjustMinuteOffsetAsync(kind, -1);
            plusBtn.Click += async (_, _) => await AdjustMinuteOffsetAsync(kind, +1);
            offsetPanel.Children.Add(minusBtn);
            offsetPanel.Children.Add(plusBtn);
            Grid.SetColumn(offsetPanel, 1);

            // Time display
            var timeTxt = new TextBlock
            {
                Text = LocalizationService.FormatTime(today.GetTime(kind), s.Use24HourFormat),
                Foreground = isNext ? emerald : primaryText,
                FontFamily = monoFont,
                FontWeight = FontWeights.Bold,
                FontSize = 15.5,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(0, 0, 12, 0)
            };
            Grid.SetColumn(timeTxt, 2);

            // Alert Bell Toggle
            var bellBtn = new Button
            {
                Content = alertOn ? "\uE7ED" : "\uEA8F", FontFamily = (FontFamily)Application.Current.Resources["IconFont"],
                Style = (Style)Application.Current.Resources["SubtlePillButtonStyle"],
                Padding = new Thickness(9, 3, 9, 3),
                FontSize = 11.5,
                Opacity = alertOn ? 1.0 : 0.45,
                ToolTip = "Toggle Adhan Alert for this prayer"
            };
            bellBtn.Click += (_, _) =>
            {
                s.EnabledAlerts[kind] = !alertOn;
                _coordinator.SaveSettings();
                RefreshDashboard();
            };
            Grid.SetColumn(bellBtn, 3);

            g.Children.Add(leftStack);
            g.Children.Add(offsetPanel);
            g.Children.Add(timeTxt);
            g.Children.Add(bellBtn);

            card.Child = g;
            StudioScheduleRowsPanel.Children.Add(card);
        }
    }

    private static int GetOffsetForPrayer(PrayerMinuteOffsets o, PrayerKind k) => k switch
    {
        PrayerKind.Fajr => o.Fajr,
        PrayerKind.Chorouq => o.Chorouq,
        PrayerKind.Dhuhr => o.Dhuhr,
        PrayerKind.Asr => o.Asr,
        PrayerKind.Maghrib => o.Maghrib,
        PrayerKind.Isha => o.Isha,
        _ => 0
    };

    private async Task AdjustMinuteOffsetAsync(PrayerKind kind, int delta)
    {
        var cur = _coordinator.Settings.Location.MinuteOffsets;
        var updated = kind switch
        {
            PrayerKind.Fajr => cur with { Fajr = Math.Clamp(cur.Fajr + delta, -45, 45) },
            PrayerKind.Chorouq => cur with { Chorouq = Math.Clamp(cur.Chorouq + delta, -45, 45) },
            PrayerKind.Dhuhr => cur with { Dhuhr = Math.Clamp(cur.Dhuhr + delta, -45, 45) },
            PrayerKind.Asr => cur with { Asr = Math.Clamp(cur.Asr + delta, -45, 45) },
            PrayerKind.Maghrib => cur with { Maghrib = Math.Clamp(cur.Maghrib + delta, -45, 45) },
            PrayerKind.Isha => cur with { Isha = Math.Clamp(cur.Isha + delta, -45, 45) },
            _ => cur
        };

        await _coordinator.UpdateLocationAsync(_coordinator.Settings.Location with { MinuteOffsets = updated });
        await LoadMonthlyCalendarAsync();
        RefreshLockScreenPreview();
    }

    private async Task PopulateCityListAsync(string query)
    {
        CityResultsStack.Children.Clear();
        bool moroccoMode = ModeMoroccoRadio.IsChecked == true;

        var primaryText = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var secondaryText = (Brush)Application.Current.Resources["SecondaryTextBrush"];
        var emerald = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];
        var subtleBg = (Brush)Application.Current.Resources["SubtleSurfaceBrush"];

        if (moroccoMode)
        {
            var matches = MoroccoCityCatalog.Search(query).Take(60).ToList();
            foreach (var city in matches)
            {
                bool active = _coordinator.Settings.Location.IsMoroccoOfficial && _coordinator.Settings.Location.HabousCode == city.HabousCode;
                var btn = new Button
                {
                    Style = (Style)Application.Current.Resources["SubtlePillButtonStyle"],
                    HorizontalContentAlignment = HorizontalAlignment.Stretch,
                    Margin = new Thickness(0, 0, 0, 6),
                    Padding = new Thickness(14, 10, 14, 10),
                    Background = subtleBg
                };

                var row = new Grid();
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

                row.Children.Add(new TextBlock
                {
                    Text = $"{city.NameLatn}  ·  {city.NameAr}",
                    Foreground = active ? emerald : primaryText,
                    FontWeight = active ? FontWeights.Bold : FontWeights.SemiBold,
                    FontSize = 13.5
                });

                var regionTxt = new TextBlock
                {
                    Text = active ? $"Active · {city.Region}" : city.Region,
                    Foreground = active ? emerald : secondaryText,
                    FontSize = 11.5,
                    VerticalAlignment = VerticalAlignment.Center
                };
                Grid.SetColumn(regionTxt, 1);
                row.Children.Add(regionTxt);

                btn.Content = row;
                btn.Click += async (_, _) =>
                {
                    var profile = MoroccoCityCatalog.ToLocationProfile(city);
                    await _coordinator.UpdateLocationAsync(profile);
                    SyncControlsFromSettings();
                    await PopulateCityListAsync(CitySearchInput.Text);
                    await LoadMonthlyCalendarAsync();
                    RefreshLockScreenPreview();
                };
                CityResultsStack.Children.Add(btn);
            }
        }
        else
        {
            _worldSearchCts?.Cancel();
            _worldSearchCts = new CancellationTokenSource();
            var token = _worldSearchCts.Token;

            var locations = await WorldGeocodingClient.SearchWorldwideAsync(_coordinator.Http, query, token);
            if (token.IsCancellationRequested) return;

            foreach (var loc in locations)
            {
                var btn = new Button
                {
                    Style = (Style)Application.Current.Resources["SubtlePillButtonStyle"],
                    HorizontalContentAlignment = HorizontalAlignment.Stretch,
                    Margin = new Thickness(0, 0, 0, 6),
                    Padding = new Thickness(14, 10, 14, 10)
                };

                var row = new Grid();
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

                row.Children.Add(new TextBlock
                {
                    Text = $"{loc.CityName}, {loc.CountryName}",
                    Foreground = primaryText,
                    FontWeight = FontWeights.SemiBold,
                    FontSize = 13.5
                });

                var metaTxt = new TextBlock
                {
                    Text = loc.IsMoroccoOfficial ? "Official Habous" : $"{loc.Latitude:F2}°, {loc.Longitude:F2}°",
                    Foreground = secondaryText,
                    FontSize = 11.5,
                    VerticalAlignment = VerticalAlignment.Center
                };
                Grid.SetColumn(metaTxt, 1);
                row.Children.Add(metaTxt);

                btn.Content = row;
                btn.Click += async (_, _) =>
                {
                    await _coordinator.UpdateLocationAsync(loc);
                    SyncControlsFromSettings();
                    await LoadMonthlyCalendarAsync();
                    RefreshLockScreenPreview();
                };
                CityResultsStack.Children.Add(btn);
            }
        }
    }

    private async Task LoadMonthlyCalendarAsync()
    {
        var days = await _coordinator.ScheduleService.GetMonthScheduleAsync(
            _coordinator.Settings.Location,
            _calendarYear,
            _calendarMonth);

        CalendarMonthLabel.Text = new DateTime(_calendarYear, _calendarMonth, 1).ToString("MMMM yyyy", CultureInfo.InvariantCulture);
        MonthlyRowsStack.Children.Clear();

        var todayDate = _coordinator.TodaySchedule.Date;
        var primaryText = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var secondaryText = (Brush)Application.Current.Resources["SecondaryTextBrush"];
        var emerald = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];
        var emeraldSoft = (Brush)Application.Current.Resources["AccentEmeraldSoftBrush"];
        var subtleBg = (Brush)Application.Current.Resources["SubtleSurfaceBrush"];
        var monoFont = (FontFamily)Application.Current.Resources["MonoFont"];

        foreach (var d in days)
        {
            bool isToday = d.Date == todayDate;
            var bd = new Border
            {
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(12, 8, 12, 8),
                Margin = new Thickness(0, 0, 0, 4),
                Background = isToday ? emeraldSoft : subtleBg,
                BorderBrush = isToday ? emerald : Brushes.Transparent,
                BorderThickness = new Thickness(isToday ? 1 : 0)
            };

            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1.2, GridUnitType.Star) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1.6, GridUnitType.Star) });
            for (int c = 0; c < 6; c++)
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            AddCell(g, 0, d.Date.ToString("dd MMM (ddd)", CultureInfo.InvariantCulture), isToday ? emerald : primaryText, null, false);
            AddCell(g, 1, LocalizationService.IsRtl(_coordinator.Settings.Language) ? d.Hijri.FormatArabic() : $"{d.Hijri.Day} {d.Hijri.MonthNameLatn}", secondaryText, null, false);
            AddCell(g, 2, d.Fajr.ToString("HH:mm"), primaryText, monoFont, true);
            AddCell(g, 3, d.Chorouq.ToString("HH:mm"), secondaryText, monoFont, true);
            AddCell(g, 4, d.Dhuhr.ToString("HH:mm"), primaryText, monoFont, true);
            AddCell(g, 5, d.Asr.ToString("HH:mm"), primaryText, monoFont, true);
            AddCell(g, 6, d.Maghrib.ToString("HH:mm"), isToday ? emerald : primaryText, monoFont, true);
            AddCell(g, 7, d.Isha.ToString("HH:mm"), primaryText, monoFont, true);

            bd.Child = g;
            MonthlyRowsStack.Children.Add(bd);
        }
    }

    private static void AddCell(Grid g, int col, string text, Brush fg, FontFamily? font, bool center)
    {
        var tb = new TextBlock
        {
            Text = text,
            Foreground = fg,
            FontSize = 12.5,
            FontWeight = FontWeights.Medium,
            HorizontalAlignment = center ? HorizontalAlignment.Center : HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Center
        };
        if (font is not null) tb.FontFamily = font;
        Grid.SetColumn(tb, col);
        g.Children.Add(tb);
    }

    private void RefreshLockScreenPreview()
    {
        if (!IsLoaded) return;
        LockScreenPreviewImage.Source = _coordinator.LockScreenService.RenderPreviewBitmap(
            _coordinator.TodaySchedule,
            _coordinator.Snapshot,
            _coordinator.Settings.Location,
            _coordinator.Settings.LockScreenPlacement,
            _coordinator.Settings.Language,
            includeSimulatedWindowsClock: true);
    }

    // ==================== UI EVENT HANDLERS ====================

    private void OnTitleBarDrag(object sender, MouseButtonEventArgs e)
    {
        if (e.ClickCount == 2)
        {
            WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
            return;
        }
        if (e.LeftButton == MouseButtonState.Pressed)
            DragMove();
    }

    private void OnNavTabChanged(object sender, RoutedEventArgs e)
    {
        if (!IsLoaded) return;
        TodayViewGrid.Visibility = NavTodayRadio.IsChecked == true ? Visibility.Visible : Visibility.Collapsed;
        LocationViewGrid.Visibility = NavLocationRadio.IsChecked == true ? Visibility.Visible : Visibility.Collapsed;
        CalendarViewBorder.Visibility = NavCalendarRadio.IsChecked == true ? Visibility.Visible : Visibility.Collapsed;
        WidgetsViewGrid.Visibility = NavWidgetsRadio.IsChecked == true ? Visibility.Visible : Visibility.Collapsed;

        if (NavWidgetsRadio.IsChecked == true)
            RefreshLockScreenPreview();
    }

    private void OnCycleLanguageClick(object sender, RoutedEventArgs e)
    {
        _coordinator.Settings.Language = _coordinator.Settings.Language switch
        {
            "en" => "fr",
            "fr" => "ar",
            _ => "en"
        };
        LangCycleBtn.Content = _coordinator.Settings.Language.ToUpperInvariant();
        _coordinator.SaveSettings(notifyThemeOrLang: true);
        _ = LoadMonthlyCalendarAsync();
    }

    private void OnToggleThemeClick(object sender, RoutedEventArgs e)
    {
        _coordinator.Settings.Theme = _coordinator.Settings.Theme == AppThemeKind.ZelligeObsidian
            ? AppThemeKind.FesAlabaster
            : AppThemeKind.ZelligeObsidian;
        ThemePaletteManager.ApplyTheme(_coordinator.Settings.Theme);
        ThemeToggleBtn.Content = _coordinator.Settings.Theme == AppThemeKind.ZelligeObsidian ? "\uE706" : "\uE708";
        _coordinator.SaveSettings(notifyThemeOrLang: true);
        _ = PopulateCityListAsync(CitySearchInput.Text);
        _ = LoadMonthlyCalendarAsync();
    }

    private void OnMinimizeClick(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;

    private void OnCloseToTrayClick(object sender, RoutedEventArgs e)
    {
        Hide();
        _coordinator.SetInteractiveSurfaceVisible(false);
    }

    private void OnQuickSurfaceToggleClick(object sender, RoutedEventArgs e)
    {
        if (_suppressUiEvents) return;
        _coordinator.Settings.TaskbarWidgetEnabled = QuickTaskbarCheck.IsChecked == true;
        _coordinator.Settings.DesktopWidgetEnabled = QuickDesktopCheck.IsChecked == true;
        _coordinator.Settings.LockScreenWidgetEnabled = QuickLockScreenCheck.IsChecked == true;
        _coordinator.SaveSettings();
        SyncControlsFromSettings();
        _onTaskbarVisibilityChanged();
        _onDesktopVisibilityChanged();
    }

    private void OnTestAdhanToneClick(object sender, RoutedEventArgs e)
    {
        _coordinator.AlertService.PlayAlertSound(_coordinator.Settings.SoundMode, _coordinator.Settings.CustomAdhanFilePath);
    }

    private void OnJumpToLocationTabClick(object sender, RoutedEventArgs e)
    {
        NavLocationRadio.IsChecked = true;
        CitySearchInput.Focus();
    }

    private async void OnLocationModeChanged(object sender, RoutedEventArgs e)
    {
        if (!IsLoaded || _suppressUiEvents) return;
        CitySearchInput.Text = "";
        await PopulateCityListAsync("");
    }

    private async void OnCitySearchTextChanged(object sender, TextChangedEventArgs e)
    {
        if (!IsLoaded || _suppressUiEvents) return;
        await PopulateCityListAsync(CitySearchInput.Text);
    }

    private async void OnMethodSelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressUiEvents || MethodComboBox.SelectedItem is not ComboBoxItem { Tag: CalculationMethodKind method })
            return;

        await _coordinator.UpdateLocationAsync(_coordinator.Settings.Location with { Method = method });
        await LoadMonthlyCalendarAsync();
    }

    private async void OnAsrSchoolChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressUiEvents) return;
        var school = AsrSchoolComboBox.SelectedIndex == 1 ? AsrJuristicSchool.Hanafi : AsrJuristicSchool.Standard;
        await _coordinator.UpdateLocationAsync(_coordinator.Settings.Location with { AsrSchool = school });
        await LoadMonthlyCalendarAsync();
    }

    private async void OnResetMinuteOffsetsClick(object sender, RoutedEventArgs e)
    {
        await _coordinator.UpdateLocationAsync(_coordinator.Settings.Location with { MinuteOffsets = new PrayerMinuteOffsets() });
        await LoadMonthlyCalendarAsync();
    }

    private async void OnForceSyncScheduleClick(object sender, RoutedEventArgs e)
    {
        RefreshApiCacheBtn.Content = "Refreshing…";
        await _coordinator.RefreshSchedulesAsync();
        await LoadMonthlyCalendarAsync();
        RefreshApiCacheBtn.Content = "Schedule up to date";
    }

    private async void OnPrevMonthClick(object sender, RoutedEventArgs e)
    {
        _calendarMonth--;
        if (_calendarMonth < 1) { _calendarMonth = 12; _calendarYear--; }
        await LoadMonthlyCalendarAsync();
    }

    private async void OnNextMonthClick(object sender, RoutedEventArgs e)
    {
        _calendarMonth++;
        if (_calendarMonth > 12) { _calendarMonth = 1; _calendarYear++; }
        await LoadMonthlyCalendarAsync();
    }

    private async void OnExportMonthCsvClick(object sender, RoutedEventArgs e)
    {
        var sfd = new SaveFileDialog
        {
            FileName = $"3ibada_{_coordinator.Settings.Location.CityName}_{_calendarYear}_{_calendarMonth:D2}.csv",
            Filter = "CSV Timetable (*.csv)|*.csv"
        };

        if (sfd.ShowDialog(this) == true)
        {
            var days = await _coordinator.ScheduleService.GetMonthScheduleAsync(_coordinator.Settings.Location, _calendarYear, _calendarMonth);
            var sb = new StringBuilder();
            sb.AppendLine("Date,Hijri,Fajr,Chorouq,Dhuhr,Asr,Maghrib,Isha,Source");
            foreach (var d in days)
            {
                sb.AppendLine($"{d.Date:yyyy-MM-dd},\"{d.Hijri.FormatLatin()}\",{d.Fajr:HH:mm},{d.Chorouq:HH:mm},{d.Dhuhr:HH:mm},{d.Asr:HH:mm},{d.Maghrib:HH:mm},{d.Isha:HH:mm},{d.Source}");
            }
            await File.WriteAllTextAsync(sfd.FileName, sb.ToString(), Encoding.UTF8);
        }
    }

    private void OnLockScreenSettingsChanged(object sender, RoutedEventArgs e)
    {
        if (_suppressUiEvents) return;
        _coordinator.Settings.LockScreenWidgetEnabled = AutoLockScreenCheck.IsChecked == true;
        _coordinator.SaveSettings();
        SyncControlsFromSettings();
    }

    private void OnLockScreenPlacementChanged(object sender, RoutedEventArgs e)
    {
        if (_suppressUiEvents || !IsLoaded) return;
        _coordinator.Settings.LockScreenPlacement = LockBottomCenterRadio.IsChecked == true
            ? LockScreenPlacement.BottomCenter
            : LockScreenPlacement.BottomRight;
        _coordinator.SaveSettings();
        RefreshLockScreenPreview();
    }

    private async void OnApplyLockScreenNowClick(object sender, RoutedEventArgs e)
    {
        ApplyLockScreenNowBtn.Content = "Applying…";
        var res = await _coordinator.ForceSyncLockScreenAsync();
        LockScreenStatusLabel.Text = res.Message;
        ApplyLockScreenNowBtn.Content = "Apply to lock screen now";
        RefreshLockScreenPreview();
    }

    private void OnChooseCustomBackdropClick(object sender, RoutedEventArgs e)
    {
        var ofd = new OpenFileDialog
        {
            Filter = "Images (*.png;*.jpg;*.jpeg;*.webp)|*.png;*.jpg;*.jpeg;*.webp"
        };
        if (ofd.ShowDialog(this) == true)
        {
            _coordinator.LockScreenService.SetCustomBackdropImage(ofd.FileName);
            RefreshLockScreenPreview();
            LockScreenStatusLabel.Text = "Custom Lock Screen backdrop loaded.";
        }
    }

    private async void OnRestoreOriginalLockScreenClick(object sender, RoutedEventArgs e)
    {
        _coordinator.Settings.LockScreenWidgetEnabled = false;
        _coordinator.SaveSettings();
        SyncControlsFromSettings();
        bool ok = await _coordinator.LockScreenService.RestoreOriginalLockScreenAsync();
        LockScreenStatusLabel.Text = ok
            ? "Original Windows Lock Screen wallpaper restored."
            : "Auto-sync disabled (no prior Lock Screen backup file needed).";
    }

    private void OnWidgetConfigCheckboxClick(object sender, RoutedEventArgs e)
    {
        if (_suppressUiEvents) return;
        _coordinator.Settings.TaskbarWidgetEnabled = SettingsTaskbarCheck.IsChecked == true;
        _coordinator.Settings.TaskbarCompactMode = SettingsTaskbarCompactCheck.IsChecked == true;
        _coordinator.Settings.DesktopWidgetEnabled = SettingsDesktopCheck.IsChecked == true;
        _coordinator.Settings.DesktopWidgetLocked = SettingsDesktopLockCheck.IsChecked == true;
        _coordinator.SaveSettings();
        SyncControlsFromSettings();
        _onTaskbarVisibilityChanged();
        _onDesktopVisibilityChanged();
    }

    private void OnTaskbarOffsetSliderChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
    {
        if (_suppressUiEvents || !IsLoaded) return;
        int val = (int)Math.Round(e.NewValue);
        _coordinator.Settings.TaskbarRightOffsetPx = val;
        TaskbarOffsetLabel.Text = $"Horizontal Offset from System Tray: {val} px (or Shift+Drag pill)";
        _coordinator.SaveSettings();
        _onTaskbarVisibilityChanged();
    }

    private void OnDesktopOpacitySliderChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
    {
        if (_suppressUiEvents || !IsLoaded) return;
        _coordinator.Settings.DesktopWidgetOpacity = Math.Round(e.NewValue, 2);
        DesktopOpacityLabel.Text = $"Desktop Card Opacity: {(int)Math.Round(e.NewValue * 100)}%";
        _coordinator.SaveSettings();
        _onDesktopVisibilityChanged();
    }

    private void OnSoundModeChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressUiEvents || SoundModeComboBox.SelectedIndex < 0) return;
        var mode = (AdhanSoundMode)SoundModeComboBox.SelectedIndex;
        if (mode == AdhanSoundMode.CustomAudioFile)
        {
            var ofd = new OpenFileDialog { Filter = "Audio Files (*.mp3;*.wav)|*.mp3;*.wav" };
            if (ofd.ShowDialog(this) == true)
                _coordinator.Settings.CustomAdhanFilePath = ofd.FileName;
        }
        _coordinator.Settings.SoundMode = mode;
        _coordinator.SaveSettings();
    }

    private void OnPreReminderChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressUiEvents || PreReminderComboBox.SelectedItem is not ComboBoxItem cbi) return;
        if (int.TryParse(cbi.Tag?.ToString(), out int mins))
        {
            _coordinator.Settings.PrePrayerReminderMinutes = mins;
            _coordinator.SaveSettings();
        }
    }

    private void OnAutoStartToggleClick(object sender, RoutedEventArgs e)
    {
        bool enable = AutoStartWindowsCheck.IsChecked == true;
        StartupRegistryService.SetEnabled(enable);
        _coordinator.Settings.AutoStartWithWindows = enable;
        _coordinator.SaveSettings();
    }

    private void OnQuitCompletelyClick(object sender, RoutedEventArgs e) => _onFullExitRequested();
}
