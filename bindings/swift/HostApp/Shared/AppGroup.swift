import Foundation

/// The app-group container the app and its share extension share. The group
/// identifier comes from the `GRAPHLAVA_APP_GROUP` build setting through the
/// `GraphLavaAppGroup` Info.plist key, so one setting names it for both targets.
enum AppGroup {
    static var identifier: String {
        Bundle.main.object(forInfoDictionaryKey: "GraphLavaAppGroup") as? String
            ?? "group.org.graphlava.hostapp"
    }

    /// The shared container, or nil when the process has no app-group
    /// entitlement (an unsigned simulator build).
    static var container: URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: identifier)
    }

    /// The database file inside a container.
    static func databaseURL(in container: URL) -> URL {
        container.appendingPathComponent("memory.glv")
    }

    /// The extension identifier: the journal's name and its exactly-once key.
    static let shareExtensionID = "share"
}
