import UIKit
import UniformTypeIdentifiers

/// The share extension's principal class: saves the shared URL or text through
/// `ShareWriter` (journal or XPC, never `Database.open`) and closes.
final class ShareViewController: UIViewController {
    private let label = UILabel()

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        label.text = "Saving…"
        label.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(label)
        NSLayoutConstraint.activate([
            label.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            label.centerYAnchor.constraint(equalTo: view.centerYAnchor),
        ])
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        Task { await save() }
    }

    private func save() async {
        guard let container = AppGroup.container else {
            return finish(error: "no app-group container: sign the extension with \(AppGroup.identifier)")
        }
        let writer = ShareWriter(container: container, extensionID: AppGroup.shareExtensionID)
        let providers = (extensionContext?.inputItems as? [NSExtensionItem] ?? [])
            .flatMap { $0.attachments ?? [] }
        do {
            for p in providers {
                if p.hasItemConformingToTypeIdentifier(UTType.url.identifier),
                   let url = try await p.loadItem(forTypeIdentifier: UTType.url.identifier) as? URL {
                    try writer.save(url: url)
                } else if p.hasItemConformingToTypeIdentifier(UTType.plainText.identifier),
                          let text = try await p.loadItem(forTypeIdentifier: UTType.plainText.identifier) as? String {
                    try writer.save(text: text)
                }
            }
            finish(error: nil)
        } catch {
            finish(error: "\(error)")
        }
    }

    @MainActor
    private func finish(error: String?) {
        if let error {
            label.text = error
            extensionContext?.cancelRequest(withError: NSError(
                domain: "org.graphlava.share", code: 1, userInfo: [NSLocalizedDescriptionKey: error]))
        } else {
            extensionContext?.completeRequest(returningItems: nil)
        }
    }
}
