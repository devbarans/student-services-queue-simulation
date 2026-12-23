import Foundation
import Observation

@MainActor
@Observable
final class SimulationModel {
    private(set) var defaults: SimulationDefaults?
    private(set) var result: SimulationResult?
    private(set) var issue: String?
    private(set) var isRunning = false
    var arrivalRate = ""
    var regularCounters = ""
    var replications = ""

    private let runEngine: @Sendable (SimulationInput) throws -> SimulationResult

    init(runEngine: @escaping @Sendable (SimulationInput) throws -> SimulationResult = { try QueueEngine.run($0) }) {
        self.runEngine = runEngine
    }

    func load() async {
        guard defaults == nil else { return }
        do {
            let defaults = try QueueEngine.defaults()
            self.defaults = defaults
            arrivalRate = Self.format(defaults.input.arrivalRate)
            regularCounters = String(defaults.input.regularCounters)
            replications = String(defaults.input.replications)
            await run()
        } catch {
            issue = error.localizedDescription
        }
    }

    func run() async {
        guard let defaults, !isRunning else { return }
        let normalizedRate = arrivalRate.trimmingCharacters(in: .whitespacesAndNewlines)
            .replacingOccurrences(of: ",", with: ".")
        guard let rate = Double(normalizedRate), defaults.arrivalRange.contains(rate) else {
            let min = Self.format(defaults.arrivalRange.lowerBound)
            let max = Self.format(defaults.arrivalRange.upperBound)
            issue = "Geliş hızını \(min)–\(max) öğrenci/saat aralığında gir."
            return
        }
        guard let counters = Self.wholeNumber(regularCounters),
              defaults.counterRange.contains(counters) else {
            issue = "Gişe sayısını \(defaults.counterRange.lowerBound)–\(defaults.counterRange.upperBound) arasında bir tam sayı olarak gir."
            return
        }
        guard let count = Self.wholeNumber(replications), defaults.replicationRange.contains(count) else {
            issue = "Tekrar sayısını \(defaults.replicationRange.lowerBound)–\(defaults.replicationRange.upperBound) arasında bir tam sayı olarak gir."
            return
        }

        issue = nil
        isRunning = true
        defer { isRunning = false }
        let input = SimulationInput(arrivalRate: rate, regularCounters: counters, replications: count)
        let engine = runEngine
        do {
            let updated = try await Task.detached(priority: .userInitiated) { try engine(input) }.value
            try Task.checkCancellation()
            result = updated
        } catch is CancellationError {
            return
        } catch {
            issue = error.localizedDescription
        }
    }

    private static func wholeNumber(_ text: String) -> UInt32? {
        UInt32(text.trimmingCharacters(in: .whitespacesAndNewlines))
    }

    static func format(_ value: Double) -> String {
        value.formatted(.number.locale(Locale(identifier: "tr_TR")).grouping(.never))
    }
}
