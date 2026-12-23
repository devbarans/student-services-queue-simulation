import Foundation

struct SimulationInput: Equatable, Sendable {
    let arrivalRate: Double
    let regularCounters: UInt32
    let replications: UInt32
}

struct SimulationDefaults: Sendable {
    let input: SimulationInput
    let arrivalRange: ClosedRange<Double>
    let counterRange: ClosedRange<UInt32>
    let replicationRange: ClosedRange<UInt32>
}

enum QueuePlan: String, CaseIterable, Identifiable, Sendable {
    case current = "S0"
    case extra = "S1"
    case documents = "S2"

    var id: String { rawValue }

    var title: String {
        switch self {
        case .current: "Mevcut düzen"
        case .extra: "Ek gişe"
        case .documents: "Belge gişesi"
        }
    }
}

struct ScenarioResult: Identifiable, Equatable, Sendable {
    let plan: QueuePlan
    let meanWait: Double
    let overTarget: Double
    let hourlyQueue: [Double]

    var id: QueuePlan { plan }
}

struct SimulationResult: Equatable, Sendable {
    let input: SimulationInput
    let replications: UInt32
    let seed: UInt64
    let target: Double
    let hours: [UInt32]
    let demandSlot: Int
    let extraCounterSlot: Int
    let scenarios: [ScenarioResult]

    func hourLabel(at index: Int) -> String {
        let minutes = hours[index]
        return String(format: "%02d:%02d", Int(minutes / 60), Int(minutes % 60))
    }
}

enum SimulationError: LocalizedError, Sendable {
    case arrivalRate
    case counterCount
    case replicationCount
    case engine

    var errorDescription: String? {
        switch self {
        case .arrivalRate: "Geliş hızı izin verilen aralığın dışında."
        case .counterCount: "Gişe sayısı izin verilen aralığın dışında."
        case .replicationCount: "Tekrar sayısı izin verilen aralığın dışında."
        case .engine: "Benzetim tamamlanamadı. Tekrar çalıştırmayı dene."
        }
    }

    static func check(_ status: Int32) throws {
        switch status {
        case Int32(QUEUE_SUCCESS): return
        case Int32(QUEUE_INVALID_RATE): throw Self.arrivalRate
        case Int32(QUEUE_INVALID_COUNTERS): throw Self.counterCount
        case Int32(QUEUE_INVALID_REPLICATIONS): throw Self.replicationCount
        default: throw Self.engine
        }
    }
}

enum QueueEngine {
    static func defaults() throws -> SimulationDefaults {
        var raw = QueueDefaults()
        try SimulationError.check(queue_demo_defaults(&raw))
        return SimulationDefaults(
            input: SimulationInput(
                arrivalRate: raw.peak_rate, regularCounters: raw.regular_counters,
                replications: raw.replications
            ),
            arrivalRange: raw.minimum_rate...raw.maximum_rate,
            counterRange: raw.minimum_counters...raw.maximum_counters,
            replicationRange: raw.minimum_replications...raw.maximum_replications
        )
    }

    static func run(_ input: SimulationInput) throws -> SimulationResult {
        var raw = QueueResults()
        try SimulationError.check(
            queue_demo_run(input.arrivalRate, input.regularCounters, input.replications, &raw)
        )
        let indices = 0..<UInt32(QUEUE_SLOT_COUNT)
        let hours = indices.map { queue_slot_start_at(&raw, $0) }
        let rows = QueuePlan.allCases.enumerated().map { index, plan in
            var scenario = queue_scenario_at(&raw, UInt32(index))
            return ScenarioResult(
                plan: plan,
                meanWait: scenario.mean_wait_minutes,
                overTarget: scenario.over_target_pct,
                hourlyQueue: indices.map { queue_slot_value_at(&scenario, $0) }
            )
        }
        return SimulationResult(
            input: input, replications: raw.replications, seed: raw.seed,
            target: raw.target_wait_minutes, hours: hours,
            demandSlot: Int(raw.demand_slot_index),
            extraCounterSlot: Int(raw.extra_counter_slot_index), scenarios: rows
        )
    }
}
