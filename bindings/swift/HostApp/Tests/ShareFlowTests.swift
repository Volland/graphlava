import Foundation
import GraphLava
import XCTest
@testable import GraphLavaHost

/// The share-extension flow through the host app's own code: the extension's
/// `ShareWriter` (compiled into this bundle as it is into the extension)
/// writes while no database is open, then the app's `MemoryStore` opens. The
/// app-group container is a temporary directory: an unsigned simulator build
/// has no app-group entitlement.
final class ShareFlowTests: XCTestCase {
    private var container: URL!

    override func setUpWithError() throws {
        container = FileManager.default.temporaryDirectory
            .appendingPathComponent("graphlava-host-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: container, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: container)
    }

    // @tg: verifies:: [[openspec:mobile-bindings#iOS extension writes#Share extension write while app is closed]] {level: e2e}
    func testShareExtensionWriteWhileAppIsClosed() async throws {
        // First launch creates the store, then the app is gone.
        var store = try await MemoryStore.open(container: container, observeLifecycle: false)
        let empty = try await store.statementCount()
        XCTAssertEqual(empty, 0)
        try await store.close()

        // The share extension runs three times while the app is not running.
        let writer = ShareWriter(container: container, extensionID: AppGroup.shareExtensionID)
        XCTAssertEqual(try writer.save(url: URL(string: "https://graphlava.org/")!), .journal(seq: 1))
        XCTAssertEqual(try writer.save(url: URL(string: "https://graphlava.org/book/")!), .journal(seq: 2))
        XCTAssertEqual(try writer.save(text: "remember this"), .journal(seq: 3))

        // The app launches: the three requests are applied in order, once.
        store = try await MemoryStore.open(container: container, observeLifecycle: false)
        let reports = await store.lastReports
        let rep = try XCTUnwrap(reports["share"])
        XCTAssertEqual([rep.applied, rep.skipped, rep.failed, rep.droppedBytes], [3, 0, 0, 0])
        let afterLaunch = try await store.statementCount()
        XCTAssertEqual(afterLaunch, 4, "two links, and a note with text and date")
        let journal = writer.client.journalURL
        let size = try FileManager.default.attributesOfItem(atPath: journal.path)[.size] as? Int
        XCTAssertEqual(size, 16, "the journal is truncated to its header")
        try await store.close()

        // Relaunching does not apply them again.
        store = try await MemoryStore.open(container: container, observeLifecycle: false)
        let again = await store.lastReports
        XCTAssertEqual(again["share"]?.applied, 0)
        let afterRelaunch = try await store.statementCount()
        XCTAssertEqual(afterRelaunch, 4)
        try await store.close()
    }

    /// A share while the app is open in the background: the journal is picked
    /// up when the app returns to the foreground.
    func testShareWhileTheAppIsInTheBackground() async throws {
        let store = try await MemoryStore.open(container: container, observeLifecycle: false)
        let writer = ShareWriter(container: container, extensionID: AppGroup.shareExtensionID)
        try writer.save(url: URL(string: "https://graphlava.org/articles/")!)
        try await store.refresh()
        let reports = await store.lastReports
        XCTAssertEqual(reports["share"]?.applied, 1)
        let afterRefresh = try await store.statementCount()
        XCTAssertEqual(afterRefresh, 1)
        try await store.close()
    }

    // @tg: verifies:: [[openspec:mobile-bindings#iOS extension writes#Corrupt journal entry]] {level: e2e}
    func testTornTailFromAKilledExtension() async throws {
        let writer = ShareWriter(container: container, extensionID: AppGroup.shareExtensionID)
        try writer.save(url: URL(string: "https://graphlava.org/a")!)
        try writer.save(url: URL(string: "https://graphlava.org/b")!)
        try writer.save(url: URL(string: "https://graphlava.org/c")!)
        // The extension was killed mid-append: the last frame is torn.
        let journal = writer.client.journalURL
        let bytes = try Data(contentsOf: journal)
        try bytes.prefix(bytes.count - 3).write(to: journal)

        let store = try await MemoryStore.open(container: container, observeLifecycle: false)
        let rep = await store.lastReports["share"]
        XCTAssertEqual(rep?.applied, 2, "the complete frames are applied")
        XCTAssertGreaterThan(rep?.droppedBytes ?? 0, 0, "the torn tail is dropped")
        let afterTornTail = try await store.statementCount()
        XCTAssertEqual(afterTornTail, 2)
        try await store.close()
    }

    /// The share extension's bundle is an `.appex`, and `Database.open`
    /// refuses to run there; the extension target links only `ExtensionClient`.
    func testExtensionBundleIsEmbedded() throws {
        let plugins = try XCTUnwrap(Bundle.main.builtInPlugInsURL)
        let appex = plugins.appendingPathComponent("GraphLavaShare.appex")
        XCTAssertTrue(FileManager.default.fileExists(atPath: appex.path), "the share extension is embedded")
        let info = try XCTUnwrap(Bundle(url: appex)?.infoDictionary)
        let ext = try XCTUnwrap(info["NSExtension"] as? [String: Any])
        XCTAssertEqual(ext["NSExtensionPointIdentifier"] as? String, "com.apple.share-services")
        XCTAssertEqual(info["GraphLavaAppGroup"] as? String,
                       Bundle.main.object(forInfoDictionaryKey: "GraphLavaAppGroup") as? String,
                       "the app and the extension name the same app group")
    }
}
