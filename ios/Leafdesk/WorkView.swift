import SwiftUI

/// One work and the highlights made in it, from the same notes files the Mac writes. Reading
/// the book itself comes in the next step.
struct WorkView: View {
    @Environment(LibraryModel.self) private var model
    let work: Work
    @State private var highlights: [Highlight] = []

    var body: some View {
        List {
            Section {
                VStack(alignment: .leading, spacing: 4) {
                    Text(work.title).font(.title2.weight(.semibold))
                    if !work.author.isEmpty {
                        Text(work.author).foregroundStyle(.secondary)
                    }
                    Text(work.format).font(.footnote).foregroundStyle(.tertiary)
                }
                .padding(.vertical, 4)
            }
            Section(highlights.isEmpty ? "No highlights yet" : "Highlights") {
                ForEach(highlights, id: \.id) { highlight in
                    VStack(alignment: .leading, spacing: 6) {
                        Text(highlight.quote)
                            .font(.system(.body, design: .serif))
                            .padding(.leading, 10)
                            .overlay(alignment: .leading) {
                                Rectangle().fill(.tertiary).frame(width: 2)
                            }
                        if !highlight.comment.isEmpty {
                            Text(highlight.comment).font(.callout)
                        }
                    }
                    .padding(.vertical, 4)
                }
            }
        }
        .navigationBarTitleDisplayMode(.inline)
        .task { highlights = await model.highlights(of: work) }
    }
}
