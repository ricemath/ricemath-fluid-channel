import RiceMathFluidChannel
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidDepthNamesTheField() {
        XCTAssertThrowsError(try flowArea(Section.rectangle(width: 2), depth: -1)) { error in
            guard let e = error as? FluidChannelError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "depth")
            XCTAssertEqual(e.position, 1)
            XCTAssertEqual(e.kindName, "invalid_input")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try flowArea(SectionF32.rectangle(width: 2), depth: Float.nan))
    }

    func testBadSectionDimension() {
        XCTAssertThrowsError(try topWidth(Section.circle(diameter: -1), depth: 0.5)) { error in
            XCTAssertEqual((error as? FluidChannelError)?.kind, .invalidInput)
        }
    }

    func testWrongStdDevLengthIsAnError() {
        XCTAssertThrowsError(
            try flowAreaPropagate(Section.rectangle(width: 2), depth: 1, stdDev: [0.1])
        ) { error in
            XCTAssertEqual((error as? FluidChannelError)?.field, "std_dev")
        }
    }

    func testVersionText() {
        XCTAssertFalse(libraryVersion().isEmpty)
    }

    func testNoteTextOfNoNote() {
        XCTAssertEqual(Note(code: 0).text, "no note")
        XCTAssertFalse(Note(code: 0).isNearLimit)
    }
}
