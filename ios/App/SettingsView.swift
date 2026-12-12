import SwiftUI
import IbadaKit
import UserNotifications

struct SettingsView: View {
    @EnvironmentObject var model: AppModel
    @State private var notificationsAllowed: Bool? = nil

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker(model.t(.language), selection: $model.settings.lang) {
                        Text("English").tag(Lang.en)
                        Text("Français").tag(Lang.fr)
                        Text("العربية").tag(Lang.ar)
                    }
                    Toggle(model.t(.timeFormat), isOn: $model.settings.hour24)
                }

                Section(model.t(.notifications)) {
                    if notificationsAllowed == false {
                        Button(model.t(.notifications)) { Task { notificationsAllowed = await Notifier.requestPermission() } }
                    }
                    ForEach(Prayer.allCases, id: \.self) { p in
                        Toggle(Strings.prayer(p, model.lang), isOn: $model.settings.alerts[p.rawValue])
                    }
                    Toggle(model.t(.adhanSound), isOn: $model.settings.adhanSound)
                    Stepper("\(model.t(.reminder)): \(model.settings.reminderMin)", value: $model.settings.reminderMin, in: 0...60, step: 5)
                }

                Section(model.t(.reminders)) {
                    Toggle(model.t(.ramadanMode), isOn: $model.settings.ramadanMode)
                    if model.settings.ramadanMode {
                        Stepper("\(model.t(.imsakMin)): \(model.settings.imsakMin)", value: $model.settings.imsakMin, in: 0...30, step: 5)
                        Stepper("\(model.t(.suhoorMin)): \(model.settings.suhoorMin)", value: $model.settings.suhoorMin, in: 0...120, step: 15)
                    }
                    Toggle(model.t(.friday), isOn: $model.settings.fridayReminders)
                    Toggle(model.t(.adhkar), isOn: $model.settings.adhkarReminders)
                    Toggle(model.t(.events), isOn: $model.settings.eventReminders)
                }

                Section(model.t(.method)) {
                    if !model.settings.location.morocco {
                        Picker(model.t(.method), selection: $model.settings.location.method) {
                            ForEach(Method.allCases, id: \.self) { Text($0.label).tag($0) }
                        }
                    }
                    Picker(model.t(.asrSchool), selection: $model.settings.location.asrHanafi) {
                        Text(model.t(.standard)).tag(false)
                        Text(model.t(.hanafi)).tag(true)
                    }
                    .pickerStyle(.segmented)
                    ForEach(Prayer.allCases, id: \.self) { p in
                        Stepper("\(Strings.prayer(p, model.lang)) \(String(format: "%+d", model.settings.location.offsets[p.rawValue]))",
                                value: $model.settings.location.offsets[p.rawValue], in: -30...30)
                    }
                }

                Section(model.t(.about)) {
                    Link("github.com/Bosaj/3ibada", destination: URL(string: "https://github.com/Bosaj/3ibada")!)
                    Text("Habous · AlAdhan · offline").font(.footnote).foregroundStyle(Palette.muted)
                }
            }
            .navigationTitle(model.t(.settings))
            .task { notificationsAllowed = await Notifier.isAllowed() }
        }
    }
}
