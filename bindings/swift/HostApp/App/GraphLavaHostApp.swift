import GraphLava
import SwiftUI

@main
struct GraphLavaHostApp: App {
    @State private var model = AppModel()
    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        WindowGroup {
            ContentView(model: model)
                .task { await model.start() }
        }
        .onChange(of: phase) { _, now in
            if now == .active { Task { await model.refresh() } }
        }
    }
}

/// Opens the store once, then re-reads the count whenever the app returns to
/// the foreground (after applying anything the share extension journaled).
@MainActor @Observable
final class AppModel {
    var statements: Int?
    var applied = 0
    var error: String?
    private var store: MemoryStore?

    func start() async {
        guard store == nil else { return }
        guard let container = AppGroup.container else {
            error = "No app-group container. Sign the app with \(AppGroup.identifier)."
            return
        }
        do {
            let s = try await MemoryStore.open(container: container)
            store = s
            await show(s)
        } catch {
            self.error = "\(error)"
        }
    }

    func refresh() async {
        guard let store else { return }
        do {
            try await store.refresh()
            await show(store)
        } catch {
            self.error = "\(error)"
        }
    }

    private func show(_ s: MemoryStore) async {
        applied = await s.lastReports.values.reduce(0) { $0 + Int($1.applied) }
        statements = try? await s.statementCount()
    }
}

struct ContentView: View {
    let model: AppModel

    var body: some View {
        VStack(spacing: 12) {
            Text("GraphLava").font(.largeTitle.bold())
            if let error = model.error {
                Text(error).foregroundStyle(.red).multilineTextAlignment(.center)
            } else if let n = model.statements {
                Text("\(n) statements").font(.title2).accessibilityIdentifier("statementCount")
                Text("\(model.applied) applied from the share extension").foregroundStyle(.secondary)
            } else {
                ProgressView()
            }
            Text("Share a link or text to “Save to GraphLava”, then come back.")
                .font(.footnote).foregroundStyle(.secondary).multilineTextAlignment(.center)
        }
        .padding()
    }
}
