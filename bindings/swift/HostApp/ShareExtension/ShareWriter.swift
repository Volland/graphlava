import Foundation
import GraphLava

/// What the share extension writes: one statement per shared item. Uses only
/// `ExtensionClient` — an extension never opens the database
/// ([[openspec:mobile-bindings#iOS extension writes]]). With no owner endpoint
/// (the usual case on iOS) each request goes to
/// `<container>/graphlava/<extensionID>.journal`, applied by the app on open.
struct ShareWriter {
    static let ns = "https://graphlava.org/sample/share#"

    let client: ExtensionClient

    init(container: URL, extensionID: String = "share", endpoint: NSXPCListenerEndpoint? = nil) {
        client = ExtensionClient(appGroupContainer: container, extensionID: extensionID, endpoint: endpoint)
    }

    /// Saves a shared web page: `<url> share:savedAt "<date>"`.
    @discardableResult
    func save(url: URL, at date: Date = Date()) throws -> Delivery {
        try client.submit([.insert(.iri(url.absoluteString), .iri(Self.ns + "savedAt"), stamp(date))])
    }

    /// Saves shared text as a note: `_:note share:text "<text>"`, one fresh
    /// node per request.
    @discardableResult
    func save(text: String, at date: Date = Date()) throws -> Delivery {
        let note = Term.iri(Self.ns + "note/" + UUID().uuidString)
        return try client.submit([
            .insert(note, .iri(Self.ns + "text"), .string(text)),
            .insert(note, .iri(Self.ns + "savedAt"), stamp(date)),
        ])
    }

    private func stamp(_ date: Date) -> Term {
        .literal(ISO8601DateFormatter().string(from: date),
                 datatype: "http://www.w3.org/2001/XMLSchema#dateTime")
    }
}
