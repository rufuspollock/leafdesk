import SwiftUI

/// Home, as on the Mac: the book to carry on with, the few last opened, and search. The full
/// list is one tap away.
struct HomeView: View {
    @Environment(LibraryModel.self) private var model
    @State private var query = ""

    var body: some View {
        NavigationStack {
            List {
                if let results = model.results {
                    Section {
                        ForEach(results) { WorkRow(work: $0) }
                        if results.isEmpty {
                            Text("No title or author matches.").foregroundStyle(.secondary)
                        }
                    }
                } else if !model.recentOpenedHere {
                    if !model.recent.isEmpty {
                        Section("With highlights") {
                            ForEach(model.recent) { WorkRow(work: $0) }
                        }
                    }
                    if !model.all.isEmpty {
                        Section {
                            NavigationLink("All books (\(model.all.count))") { AllView() }
                        }
                    }
                } else {
                    if let next = model.recent.first {
                        Section("Carry on reading") { WorkRow(work: next) }
                    }
                    if model.recent.count > 1 {
                        Section("Lately") {
                            ForEach(model.recent.dropFirst()) { WorkRow(work: $0) }
                        }
                    }
                    if !model.all.isEmpty {
                        Section {
                            NavigationLink("All books (\(model.all.count))") { AllView() }
                        }
                    }
                }
                if let status = model.status {
                    Section { Text(status).foregroundStyle(.secondary) }
                }
            }
            .overlay { if model.loading { ProgressView() } }
            .navigationTitle("Leafdesk")
            .searchable(text: $query, prompt: "Find by title or author")
            // Nothing is looked for while typing, only when Search is pressed.
            .onSubmit(of: .search) { Task { await model.search(query) } }
            .onChange(of: query) { model.results = nil }
            .navigationDestination(for: String.self) { record in
                if let work = (model.all + (model.results ?? [])).first(where: { $0.record == record }) {
                    WorkView(work: work)
                }
            }
            .refreshable { await model.load() }
        }
    }
}

struct AllView: View {
    @Environment(LibraryModel.self) private var model

    var body: some View {
        List(model.all) { WorkRow(work: $0) }
            .navigationTitle("All books")
    }
}

struct WorkRow: View {
    let work: Work

    var body: some View {
        NavigationLink(value: work.record) {
            VStack(alignment: .leading, spacing: 2) {
                Text(work.title).font(.body.weight(.medium)).lineLimit(2)
                HStack(spacing: 6) {
                    if !work.author.isEmpty { Text(work.author) }
                    if work.notes > 0 { Text("· \(work.notes) \(work.notes == 1 ? "note" : "notes")") }
                    if let progress = work.progress, progress > 0.004 {
                        Text(progress >= 0.995 ? "· finished" : "· \(Int(progress * 100))%")
                    }
                }
                .font(.footnote)
                .foregroundStyle(.secondary)
                .lineLimit(1)
            }
        }
    }
}
