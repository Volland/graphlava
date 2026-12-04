import Foundation
import GraphLava

/// The app's database: opened in the app-group container, which applies every
/// pending extension journal before `open` returns.
actor MemoryStore {
    let db: Database
    let container: URL
    /// The journals applied by the last open or refresh, by extension ID.
    private(set) var lastReports: [String: JournalReport]

    private init(db: Database, container: URL, reports: [String: JournalReport]) {
        self.db = db
        self.container = container
        self.lastReports = reports
    }

    /// Opens (or creates) `memory.glv` in `container` and applies the share
    /// extension's journal. `observeLifecycle` is off in tests, which drive
    /// suspend themselves.
    static func open(container: URL, observeLifecycle: Bool = true) async throws -> MemoryStore {
        let db = try await Database.open(
            AppGroup.databaseURL(in: container),
            options: OpenOptions(appGroup: true, appGroupContainer: container,
                                 observeLifecycle: observeLifecycle))
        return MemoryStore(db: db, container: container, reports: await db.journalReports)
    }

    /// Applies journals written while the app was in the background (the
    /// extension cannot reach a suspended app over XPC).
    func refresh() async throws {
        lastReports = try await db.applyJournals(in: container)
    }

    /// The number of statements in the store.
    func statementCount() async throws -> Int {
        try await db.read { try $0.find().count }
    }

    func close() async throws {
        try await db.close()
    }
}
