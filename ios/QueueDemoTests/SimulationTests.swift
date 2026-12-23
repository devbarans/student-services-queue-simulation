import Foundation
import XCTest
@testable import QueueDemo

final class SimulationTests: XCTestCase {
    private struct Fixture: Decodable {
        struct Row: Decodable {
            let id: String
            let mean: Double
            let overTarget: Double
            let queues: [Double]
        }

        let rate: Double
        let replications: UInt32
        let hours: [String]
        let scenarios: [Row]
    }

    func testRustBridgeMatchesCliReportsForEveryFixture() throws {
        let bundle = Bundle(for: Self.self)
        let url = try XCTUnwrap(bundle.url(forResource: "cli-results", withExtension: "json"))
        let fixtures = try JSONDecoder().decode([Fixture].self, from: Data(contentsOf: url))
        let defaults = try QueueEngine.defaults()
        XCTAssertEqual(defaults.input.arrivalRate, 37)
        XCTAssertEqual(defaults.input.regularCounters, 2)
        XCTAssertEqual(defaults.input.replications, 1000)
        XCTAssertEqual(fixtures.map(\.rate), [37, 50, 37])
        XCTAssertEqual(fixtures.map(\.replications), [1000, 1000, 30])
        for fixture in fixtures {
            let input = SimulationInput(
                arrivalRate: fixture.rate, regularCounters: defaults.input.regularCounters,
                replications: fixture.replications
            )
            let actual = try QueueEngine.run(input)
            XCTAssertEqual(actual.seed, 20261202)
            XCTAssertEqual(actual.replications, fixture.replications)
            XCTAssertEqual(actual.target, 15)
            XCTAssertEqual(actual.scenarios.count, 3)
            XCTAssertEqual(actual.hours.indices.map { actual.hourLabel(at: $0) }, fixture.hours)
            for (result, expected) in zip(actual.scenarios, fixture.scenarios) {
                XCTAssertEqual(result.plan.rawValue, expected.id)
                XCTAssertEqual(result.meanWait, expected.mean, accuracy: 0.000001)
                XCTAssertEqual(result.overTarget, expected.overTarget, accuracy: 0.000001)
                XCTAssertEqual(result.hourlyQueue.count, expected.queues.count)
                for (value, reference) in zip(result.hourlyQueue, expected.queues) {
                    XCTAssertEqual(value, reference, accuracy: 0.000001)
                }
            }
        }
    }

    func testRustBridgeRejectsInvalidInput() {
        XCTAssertThrowsError(try QueueEngine.run(.init(arrivalRate: .nan, regularCounters: 2, replications: 30))) {
            XCTAssertEqual($0 as? SimulationError, .arrivalRate)
        }
        XCTAssertThrowsError(try QueueEngine.run(.init(arrivalRate: 37, regularCounters: 1, replications: 30))) {
            XCTAssertEqual($0 as? SimulationError, .counterCount)
        }
        for replications: UInt32 in [0, 1, 10_001] {
            XCTAssertThrowsError(
                try QueueEngine.run(.init(arrivalRate: 37, regularCounters: 2, replications: replications))
            ) {
                XCTAssertEqual($0 as? SimulationError, .replicationCount)
            }
        }
    }

    @MainActor
    func testRepeatedRunsRecoverFromInvalidInput() async throws {
        let model = SimulationModel()
        await model.load()
        let initial = try XCTUnwrap(model.result)
        model.arrivalRate = "0"
        await model.run()
        XCTAssertNotNil(model.issue)
        XCTAssertEqual(model.result, initial)

        model.arrivalRate = "50,0"
        await model.run()
        let updated = try XCTUnwrap(model.result)
        XCTAssertNil(model.issue)
        XCTAssertNotEqual(updated, initial)

        model.regularCounters = "3"
        await model.run()
        let staffed = try XCTUnwrap(model.result)
        XCTAssertEqual(staffed.input.regularCounters, 3)
        XCTAssertNotEqual(staffed.scenarios, updated.scenarios)

        for invalid in ["", "1", "10001", "30,5", "-5"] {
            model.replications = invalid
            await model.run()
            XCTAssertNotNil(model.issue)
            XCTAssertEqual(model.result, staffed)
        }

        model.replications = "30"
        await model.run()
        let shorter = try XCTUnwrap(model.result)
        XCTAssertNil(model.issue)
        XCTAssertEqual(shorter.replications, 30)
        XCTAssertNotEqual(shorter.scenarios, staffed.scenarios)

        model.arrivalRate = "37"
        model.regularCounters = "2"
        model.replications = "1000"
        await model.run()
        XCTAssertEqual(model.result, initial)
    }

    @MainActor
    func testModelReportsEngineFailureAndEndsLoading() async {
        let model = SimulationModel(runEngine: { _ in throw SimulationError.engine })
        await model.load()
        XCTAssertNil(model.result)
        XCTAssertFalse(model.isRunning)
        XCTAssertEqual(model.issue, SimulationError.engine.errorDescription)
    }
}
