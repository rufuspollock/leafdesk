import Foundation
import Observation

/// The library on this device, read through leafdesk-core. All the engine's work runs off the
/// main thread; the screens only see the results.
@MainActor
@Observable
final class LibraryModel {
    var recent: [Work] = []
    /// False when `recent` is not books opened here but, on a device that has opened nothing
    /// yet, the books being read or with highlights.
    var recentOpenedHere = true
    var all: [Work] = []
    /// What was found, once Search was pressed; nil while words are still being typed.
    var results: [Work]?
    /// A plain sentence when something needs saying; nil when all is well.
    var status: String?
    var loading = false

    private var library: Library?

    /// The library's folder in the app's Documents, which the Files app shows. Until the app
    /// fetches the library itself, a copy of the library folder can be put here.
    let root: URL = URL.documentsDirectory.appending(path: "library")
    /// The index and caches: the app's own, never shown in Files.
    private let dataDir: URL = URL.applicationSupportDirectory.appending(path: "Leafdesk")

    func load() async {
        loading = true
        defer { loading = false }
        guard FileManager.default.fileExists(atPath: root.appending(path: "sources").path) else {
            status = "No library here yet. In the Files app, put a copy of your library folder in On My iPhone ▸ Leafdesk, named “library”. Syncing it with your Mac comes next."
            return
        }
        let root = root.path, data = dataDir.path
        do {
            let (library, unread, opened, recent, all) = try await Task.detached {
                let library = try Library.open(root: root, dataDir: data)
                let unread = try library.index()
                var recent = try library.recent(limit: 6)
                let opened = !recent.isEmpty
                if !opened { recent = try library.reading(limit: 8) }
                return (library, unread, opened, recent, try library.all(limit: 10_000))
            }.value
            self.recentOpenedHere = opened
            self.library = library
            self.recent = recent
            self.all = all
            status = unread > 0 ? "\(unread) records could not be read." : nil
        } catch {
            status = "Couldn’t open the library. \(plain(error))"
        }
    }

    func search(_ query: String) async {
        let query = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let library, !query.isEmpty else {
            results = nil
            return
        }
        let found = try? await Task.detached { try library.search(query: query) }.value
        results = found ?? []
    }

    func highlights(of work: Work) async -> [Highlight] {
        guard let library else { return [] }
        let record = work.record
        return (try? await Task.detached { try library.highlights(record: record) }.value) ?? []
    }
}

/// The engine's own words for what went wrong.
private func plain(_ error: Error) -> String {
    if case LeafError.Failed(let message) = error { return message }
    return error.localizedDescription
}

extension Work: Identifiable {
    public var id: String { record }
}
