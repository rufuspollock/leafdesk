import SwiftUI

/// Leafdesk on the phone: the library and its notes, read with the same engine as the Mac.
/// This first version only reads. See docs/research/iphone-app.md.
@main
struct LeafdeskApp: App {
    @State private var model = LibraryModel()

    var body: some Scene {
        WindowGroup {
            HomeView()
                .environment(model)
                .task { await model.load() }
        }
    }
}
