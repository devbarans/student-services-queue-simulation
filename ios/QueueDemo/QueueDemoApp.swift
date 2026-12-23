import Charts
import SwiftUI

@main
struct QueueDemoApp: App {
    var body: some Scene {
        WindowGroup { SimulationView().preferredColorScheme(.light) }
    }
}

private extension QueuePlan {
    var color: Color {
        switch self {
        case .current: Color(red: 0.19, green: 0.37, blue: 0.60)
        case .extra: Color(red: 0.00, green: 0.47, blue: 0.42)
        case .documents: Color(red: 0.64, green: 0.30, blue: 0.09)
        }
    }
}

struct SimulationView: View {
    @State private var model = SimulationModel()
    @FocusState private var focus: Field?

    private enum Field { case arrivalRate, counters, replications }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 15) {
                header
                inputs
                if let result = model.result {
                    summary(result)
                    queueChart(result)
                }
            }
            .padding(.horizontal, 18)
            .padding(.vertical, 12)
            .frame(maxWidth: 640)
            .frame(maxWidth: .infinity)
        }
        .background(Color(uiColor: .systemGroupedBackground))
        .scrollDismissesKeyboard(.interactively)
        .toolbar {
            ToolbarItemGroup(placement: .keyboard) {
                Spacer()
                Button("Tamam") { focus = nil }
            }
        }
        .task { await model.load() }
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text("Öğrenci işleri")
                .font(.largeTitle.bold())
                .accessibilityAddTraits(.isHeader)
            Text("Kayıt kuyruğu benzetimi")
                .font(.subheadline)
                .foregroundStyle(.secondary)
        }
        .padding(.horizontal, 2)
    }

    private var inputs: some View {
        VStack(alignment: .leading, spacing: 11) {
            HStack(alignment: .top, spacing: 10) {
                field(
                    "Öğrenci/saat", value: $model.arrivalRate, keyboard: .decimalPad,
                    field: .arrivalRate, id: "arrivalRate"
                )
                field(
                    "Mevcut gişe", value: $model.regularCounters, keyboard: .numberPad,
                    field: .counters, id: "regularCounters"
                )
                field(
                    "Tekrar sayısı", value: $model.replications, keyboard: .numberPad,
                    field: .replications, id: "replications"
                )
            }
            if let result = model.result {
                Text("Geliş hızı \(result.hourLabel(at: result.demandSlot)) dilimi için. Öğlen 1 gişe açık.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Button {
                focus = nil
                Task { await model.run() }
            } label: {
                HStack {
                    if model.isRunning { ProgressView().tint(.white) }
                    Text(model.isRunning ? "Hesaplanıyor…" : "Benzetimi çalıştır")
                        .fontWeight(.semibold)
                }
                .frame(maxWidth: .infinity)
                .frame(minHeight: 34)
            }
            .buttonStyle(.borderedProminent)
            .tint(QueuePlan.extra.color)
            .disabled(model.isRunning || model.defaults == nil)
            .accessibilityIdentifier("runSimulation")
            if let issue = model.issue {
                Label(issue, systemImage: "exclamationmark.circle")
                    .font(.subheadline)
                    .foregroundStyle(.red)
                    .accessibilityIdentifier("inputIssue")
            }
        }
        .panel()
    }

    private func field(
        _ title: String, value: Binding<String>, keyboard: UIKeyboardType, field: Field, id: String
    ) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.subheadline.weight(.medium))
                .foregroundStyle(.secondary)
                .accessibilityHidden(true)
            TextField(title, text: value)
                .font(.title3.monospacedDigit().weight(.semibold))
                .keyboardType(keyboard)
                .focused($focus, equals: field)
                .padding(.horizontal, 11)
                .frame(minHeight: 44)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(Color(uiColor: .tertiarySystemFill), in: RoundedRectangle(cornerRadius: 8))
                .contentShape(Rectangle())
                .onTapGesture { focus = field }
                .accessibilityLabel(title)
                .accessibilityIdentifier(id)
                .disabled(model.isRunning || model.defaults == nil)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func summary(_ result: SimulationResult) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Bekleme süreleri")
                .font(.headline)
                .accessibilityAddTraits(.isHeader)
            Text("Sentetik veri · \(String(result.replications)) tekrar · \(SimulationModel.format(result.input.arrivalRate)) öğrenci/saat · \(result.input.regularCounters) gişe")
                .font(.caption)
                .foregroundStyle(.secondary)
                .accessibilityIdentifier("resultInputs")

            Grid(alignment: .leading, horizontalSpacing: 8, verticalSpacing: 7) {
                GridRow {
                    Text("Düzen").frame(maxWidth: .infinity, alignment: .leading)
                    Text("Ort. (dk)").gridColumnAlignment(.trailing)
                    Text(">\(SimulationModel.format(result.target)) dk").gridColumnAlignment(.trailing)
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)

                Divider().gridCellUnsizedAxes(.horizontal)

                ForEach(result.scenarios) { row in
                    GridRow {
                        Text("\(row.plan.rawValue)  \(row.plan.title)")
                            .foregroundStyle(row.plan.color)
                            .fontWeight(.semibold)
                        Text(number(row.meanWait))
                            .accessibilityIdentifier("meanWait-\(row.plan.rawValue)")
                        Text("%\(number(row.overTarget))")
                            .accessibilityIdentifier("longWait-\(row.plan.rawValue)")
                    }
                    .font(.subheadline.monospacedDigit())
                }
            }
        }
        .panel()
    }

    private func queueChart(_ result: SimulationResult) -> some View {
        let series = result.scenarios.map { $0.plan.rawValue }
        return VStack(alignment: .leading, spacing: 7) {
            Text("Saatlik ortalama kuyruk")
                .font(.headline)
                .accessibilityAddTraits(.isHeader)
            Text("Bekleyen öğrenci sayısı (zaman ağırlıklı)")
                .font(.caption)
                .foregroundStyle(.secondary)

            Chart {
                ForEach(result.scenarios) { row in
                    ForEach(result.hours.indices, id: \.self) { index in
                        LineMark(
                            x: .value("Saat", index), y: .value("Bekleyen", row.hourlyQueue[index])
                        )
                        .foregroundStyle(by: .value("Düzen", row.plan.rawValue))
                        .lineStyle(by: .value("Düzen", row.plan.rawValue))
                        PointMark(
                            x: .value("Saat", index), y: .value("Bekleyen", row.hourlyQueue[index])
                        )
                        .foregroundStyle(by: .value("Düzen", row.plan.rawValue))
                        .symbol(by: .value("Düzen", row.plan.rawValue))
                        .symbolSize(22)
                    }
                }
            }
            .chartForegroundStyleScale(domain: series, range: result.scenarios.map { $0.plan.color })
            .chartXAxis {
                AxisMarks(values: [0, 2, 4, 6, 7]) { value in
                    AxisTick()
                    AxisValueLabel {
                        if let index = value.as(Int.self) {
                            Text(result.hourLabel(at: index)).font(.caption2.monospacedDigit())
                        }
                    }
                }
            }
            .chartYAxis { AxisMarks(position: .leading, values: .automatic(desiredCount: 4)) }
            .chartLegend(position: .top, alignment: .leading)
            .frame(height: 155)
            .accessibilityIdentifier("hourlyQueueChart")

            let slot = result.extraCounterSlot
            let peakValues = result.scenarios.map { "\($0.plan.rawValue) \(number($0.hourlyQueue[slot]))" }
            Text("Ek gişe \(result.hourLabel(at: slot)) · \(peakValues.joined(separator: "  /  "))")
                .font(.caption.monospacedDigit())
                .foregroundStyle(.secondary)
                .accessibilityIdentifier("hourlyQueueValues")
        }
        .panel()
    }

    private func number(_ value: Double) -> String {
        value.formatted(.number.precision(.fractionLength(2)).locale(Locale(identifier: "tr_TR")))
    }
}

private extension View {
    func panel() -> some View {
        padding(13)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 14))
    }
}
