import XCTest

final class QueueDemoUITests: XCTestCase {
    @MainActor
    func testDemoUpdatesTableAndChartAndRecoversFromInvalidInput() {
        let app = XCUIApplication()
        app.launch()
        let run = app.buttons["runSimulation"]
        let rate = app.textFields["arrivalRate"]
        let replications = app.textFields["replications"]
        let inputs = app.staticTexts["resultInputs"]
        let queue = app.staticTexts["hourlyQueueValues"]
        let firstMean = app.staticTexts["meanWait-S0"]
        let secondMean = app.staticTexts["meanWait-S1"]
        let firstLongWait = app.staticTexts["longWait-S0"]

        XCTAssertTrue(firstMean.waitForExistence(timeout: 10))
        XCTAssertEqual(rate.value as? String, "37")
        XCTAssertEqual(replications.value as? String, "1000")
        XCTAssertTrue(inputs.label.contains("1000 tekrar"))
        XCTAssertEqual(firstMean.label, "5,63")
        XCTAssertEqual(secondMean.label, "3,50")
        XCTAssertEqual(firstLongWait.label, "%11,26")
        XCTAssertTrue(queue.label.contains("S0 5,88"))
        XCTAssertTrue(queue.label.contains("S1 2,70"))
        let initialQueue = queue.label

        replace(rate, with: "0")
        run.tap()
        let issue = app.descendants(matching: .any)["inputIssue"].firstMatch
        XCTAssertTrue(issue.waitForExistence(timeout: 5))
        XCTAssertEqual(firstMean.label, "5,63")

        replace(rate, with: "50")
        run.tap()
        let changed = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label == %@", "8,00"), object: firstMean
        )
        XCTAssertEqual(XCTWaiter.wait(for: [changed], timeout: 10), .completed)
        XCTAssertEqual(secondMean.label, "5,55")
        XCTAssertEqual(firstLongWait.label, "%18,79")
        XCTAssertFalse(issue.exists)
        XCTAssertNotEqual(queue.label, initialQueue)
        XCTAssertTrue(queue.label.contains("11:00"))
        XCTAssertTrue(app.descendants(matching: .any)["hourlyQueueChart"].firstMatch.exists)

        replace(rate, with: "37")
        run.tap()
        let restored = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label == %@", "5,63"), object: firstMean
        )
        XCTAssertEqual(XCTWaiter.wait(for: [restored], timeout: 10), .completed)
        XCTAssertEqual(queue.label, initialQueue)

        replace(replications, with: "1")
        run.tap()
        XCTAssertTrue(issue.waitForExistence(timeout: 5))
        XCTAssertEqual(firstMean.label, "5,63")

        replace(replications, with: "30")
        run.tap()
        let shorter = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label == %@", "5,86"), object: firstMean
        )
        XCTAssertEqual(XCTWaiter.wait(for: [shorter], timeout: 10), .completed)
        XCTAssertEqual(secondMean.label, "3,59")
        XCTAssertTrue(inputs.label.contains("30 tekrar"))
        XCTAssertFalse(issue.exists)
    }

    @MainActor
    private func replace(_ field: XCUIElement, with text: String) {
        field.tap()
        let value = field.value as? String ?? ""
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: value.count) + text)
    }
}
