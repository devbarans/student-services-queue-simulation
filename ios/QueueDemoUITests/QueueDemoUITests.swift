import XCTest

final class QueueDemoUITests: XCTestCase {
    @MainActor
    func testClassroomDemoUpdatesTableAndChartAndRecoversFromInvalidInput() {
        let app = XCUIApplication()
        app.launch()
        let run = app.buttons["runSimulation"]
        let rate = app.textFields["arrivalRate"]
        let queue = app.staticTexts["hourlyQueueValues"]
        let firstMean = app.staticTexts["meanWait-S0"]
        let secondMean = app.staticTexts["meanWait-S1"]
        let firstLongWait = app.staticTexts["longWait-S0"]

        XCTAssertTrue(firstMean.waitForExistence(timeout: 10))
        XCTAssertEqual(rate.value as? String, "37")
        XCTAssertEqual(firstMean.label, "5,86")
        XCTAssertEqual(secondMean.label, "3,59")
        XCTAssertEqual(firstLongWait.label, "%12,41")
        XCTAssertTrue(queue.label.contains("S0 6,08"))
        XCTAssertTrue(queue.label.contains("S1 2,68"))
        let initialQueue = queue.label

        replace(rate, with: "0")
        run.tap()
        let issue = app.descendants(matching: .any)["inputIssue"].firstMatch
        XCTAssertTrue(issue.waitForExistence(timeout: 5))
        XCTAssertEqual(firstMean.label, "5,86")

        replace(rate, with: "50")
        run.tap()
        let changed = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label == %@", "7,76"), object: firstMean
        )
        XCTAssertEqual(XCTWaiter.wait(for: [changed], timeout: 10), .completed)
        XCTAssertEqual(secondMean.label, "5,42")
        XCTAssertEqual(firstLongWait.label, "%17,43")
        XCTAssertFalse(issue.exists)
        XCTAssertNotEqual(queue.label, initialQueue)
        XCTAssertTrue(queue.label.contains("11:00"))
        XCTAssertTrue(app.descendants(matching: .any)["hourlyQueueChart"].firstMatch.exists)

        replace(rate, with: "37")
        run.tap()
        let restored = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label == %@", "5,86"), object: firstMean
        )
        XCTAssertEqual(XCTWaiter.wait(for: [restored], timeout: 10), .completed)
        XCTAssertEqual(queue.label, initialQueue)
    }

    @MainActor
    private func replace(_ field: XCUIElement, with text: String) {
        field.tap()
        let value = field.value as? String ?? ""
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: value.count) + text)
    }
}
