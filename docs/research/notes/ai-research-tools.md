# AI research and reading tools (landscape as of 2026-12-12)

Method note: about 14 searches and fetches. Only a few vendor pages could be read directly; most pricing comes from aggregator sites and is marked "unverified". No Reddit or Hacker News thread bodies were readable, so user love/hate is thin and mostly from the Zotero forum and reviews. Official screenshot URLs were not collected for any tool (unverified); use the vendor page given instead.

## Which tools are a kept library, and which are one-off Q&A surfaces?

### Takeaway
Most hosted "AI research" tools are discovery or Q&A surfaces over a cloud collection; the long-lived library lives in Zotero, Readwise or the user's own folder. NotebookLM and Readwise Reader are the two hosted products that behave like a kept collection, and both keep it in their cloud.

### Cited Findings
- NotebookLM (renamed Gemini Notebook in July 2026 per a secondary source, unverified against Google) keeps notebooks of sources, up to 100/200/500 notebooks per user and 50/100/300/500/600 sources per notebook depending on plan (No AI plan / Plus / Pro / Ultra 20 TB / Ultra 30 TB) — [Google support, read 2026-12-12](https://support.google.com/notebooklm/answer/16213268?hl=en); rename claim from [saascrmreview](https://saascrmreview.com/notebooklm-pricing/)
- NotebookLM per-source cap is 500,000 words or 200 MB for local uploads — [Google help via search summary](https://support.google.com/notebooklm/answer/16269187?hl=en); a third-party guide says there is no built-in export, only notes to Google Docs/Sheets and "convert notes to source" — [fast.io](https://fast.io/resources/notebooklm-file-limit.md), [Google notes help](https://support.google.com/notebooklm/answer/16262519?hl=en). A Google forum post reports some notes converted to sources are not retrieved in chat — [discuss.ai.google.dev](https://discuss.ai.google.dev/t/source-retrival-not-working/176462)
- Readwise Reader is a read-later and reading library (articles, PDFs, EPUBs) with Ghostreader AI (summarize, explain, translate; Highlights plan lets you chat with your highlights), cloud-hosted and closed — [Readwise pricing page, read 2026-12-12](https://readwise.io/pricing/reader)
- Elicit, Consensus, Scite, SciSpace, Paperguide, Undermind are search and extraction surfaces over paper databases; Elicit and Paperguide let you upload PDFs and extract into tables — [Elicit plans help](https://support.elicit.com/en/articles/8670209) (page returned 404 on direct fetch; only a search snippet seen), [Paperguide](https://paperguide.ai/blog/consensus-alternatives/) (vendor blog, promotional). Per-tool library details unverified.
- Litmaps, ResearchRabbit, Connected Papers are citation-graph discovery tools; Connected Papers is described as clean one-shot graphs versus ResearchRabbit collaborative collections — [tooliverse](https://tooliverse.ai/compare/connected-papers-vs-researchrabbit); background on the family — [Aaron Tay](https://aarontay.substack.com/p/citation-based-literature-mapping-tools)
- Humata, ChatPDF, Scholarcy are per-document chat or summary tools; Scholarcy says cancelling does not lose your summaries — [Scholarcy](https://www.scholarcy.com/pricing). Humata free tier reported as 60 pages a month (unverified) — [aisotools](https://aisotools.com/pricing/humata-ai)
- Kindle "Ask this Book" (Dec 2025 iOS, US, English, spoiler-free up to reading position; authors cannot opt out) is an in-reader Q&A surface, not a library — [MacRumors](https://www.macrumors.com/2025/12/15/kindle-app-ios-gains-in-book-ai-chatbot/); reported rolling out to 2026 Kindle models, possibly US only — [TechRadar](https://techradar.com/tablets/ereaders/amazons-ask-this-book-feature-is-finally-rolling-out-to-kindles-but-certain-models-and-regions-may-be-excluded)
- Readest is open source with translation; AI summarisation is listed as planned, and no chat-with-book feature was confirmed (search results mostly concerned a different app, ReadAny, GPL-3.0) — [Readest App Store](https://apps.apple.com/us/app/id6738622779), [ReadAny](https://github.com/codeDogQBY/ReadAny)
- Local options: Smart Connections (local embeddings, related-note discovery), Copilot for Obsidian (vault chat, can use Ollama or LM Studio), Khoj (self-hosted, open source), AnythingLLM (standalone app, local LLMs, cited answers) — [Obsidian plugin radar](https://wetheflywheel.com/en/radar/obsidian-ai-plugins/), [Khoj plugin page](https://community.obsidian.md/plugins/khoj), [comparison](https://www.promptquorum.com/power-local-llm/local-llm-knowledge-retrieval-compared); these are blog roundups, not vendor docs
- Apple Books: no AI feature found in search (gap)

### Inferences
- A user's real "library" is almost never inside the AI tool; the AI tools are views over it. A files-first library is therefore the durable layer, and these tools are consumers of it.
- NotebookLM is the nearest competitor to "ask your library", but its source cap (50 to 600) and cloud-only storage mean it holds a working set, not a whole library.

### Gaps
- Primary-source detail on Elicit, Consensus, Scite, SciSpace, Paperguide, Undermind, Litmaps, ResearchRabbit, Connected Papers, Humata and ChatPDF library and export behaviour was not read.
- Semantic Reader: search returned nothing; unverified.
- Perplexity, ChatGPT and Claude Projects as paper libraries: not researched in this pass.

## How do they ingest an existing library, and how do notes and highlights get out?

### Takeaway
Zotero is the ingest and export hub, reached through plugins and MCP servers. Readwise has the best documented export path via its MCP server. NotebookLM has the weakest export.

### Cited Findings
- Readwise MCP (official, hosted at mcp2.readwise.io/mcp) can export documents, list and search documents, get highlights, tag, create highlights and move documents; it connects to Claude Desktop, Claude Code, ChatGPT, Codex, Cursor, Perplexity (Pro plan or higher) — [Readwise docs, read 2026-12-12](https://docs.readwise.io/tools/mcp)
- NotebookLM export is limited to notes to Google Docs or Sheets; a third-party batch Markdown exporter is discussed on Product Hunt, promotional and unverified — [Google notes help](https://support.google.com/notebooklm/answer/16262519?hl=en), [Product Hunt](https://www.producthunt.com/p/notebooklm-to-pdf/notebooklm-to-pdf-word-markdown-export)
- Zocrates (Zotero plugin) converts PDFs, web snapshots and Zotero notes into Markdown bundles that Claude Code, Codex or similar can be pointed at directly — [Zotero forum](https://forums.zotero.org/discussion/134727/plugin-zocrates-open-source-agentic-research-assistant)
- ResearchRabbit's Zotero sync: a review titled "the Zotero Catch" exists but its content was not read — [aitoolsbakery](https://aitoolsbakery.com/?p=20315) (unverified)

### Inferences
- A files-first reader that writes highlights and notes as Markdown beside the source file matches what the strongest agent workflows already build by hand (Zocrates, fast.ai below).

### Gaps
- Upload limits and Zotero import for the discovery tools were not checked.

## What does AI now make easy that used to need a dedicated product?

### Takeaway
General agents now do metadata extraction, summaries, highlight handling and Zotero housekeeping through plugins and MCP, so these are features of a pipeline rather than reasons to buy a product. Conversion quality of PDF to text is still the weak point.

### Cited Findings
- llm-for-zotero offers an agent mode for library-wide read, search, tagging, metadata, import and note editing; its Claude Code mode is experimental and lacks native Zotero API operations — [GitHub README](https://github.com/yilewang/llm-for-zotero), [README raw](https://raw.githubusercontent.com/yilewang/llm-for-zotero/HEAD/README.md)
- "AI Summary for Zotero" saves AI-generated summaries as notes — [Zotero forum](https://forums.zotero.org/discussion/131505/plugin-ai-summary-for-zotero-save-ai-generated-paper-summaries)
- ZotPilot: MCP server for semantic search, classification and literature-review drafting from a local Zotero library, no Zotero plugin needed — [Zotero forum](https://forums.zotero.org/discussion/130483/zotpilot-mcp-server-for-semantic-search-classification-and-literature-review-drafting-from-your-z)
- fast.ai's close-reading workflow: convert PDFs to Markdown, generate chapter summaries as context, tell the model not to spoil; needs coding ability — [fast.ai](https://www.fast.ai/posts/2026-01-21-reading-LLMs/)
- Plain-text conversion strips structure and garbles equations; one workflow prefers raw LaTeX source from arXiv — [Paul Goldsmith-Pierson](https://paulgp.substack.com/p/llm-friendly-academic-papers-a-proposal), [Harvard workflow](https://ai.physics.harvard.edu/share-workflows/workflows/learn-effectively-from-ai)
- One post claims Claude's Read tool caps PDFs at 20 pages per request with page ranges for large files; possibly outdated — [yiqinfu.github.io](https://yiqinfu.github.io/posts/2026-03-11-llm-lit-review)
- Readwise Ghostreader does summarise, explain and translate in the reader — [Readwise](https://readwise.io/pricing/reader)
- Flashcard generation, citation linking: no concrete 2026 source gathered (gap). Scite's citation-context linking is its core product, unverified here.

### Inferences
- Metadata extraction and summaries are now commodity prompts; the open problem for Leafdesk is reliable PDF/EPUB to clean Markdown plus stable identifiers, not the AI call.

### Gaps
- No source for AI flashcard generation or EPUB metadata extraction.

## Do users want "ask your library" in the reader, or a general AI tool pointed at Markdown?

### Takeaway
Evidence found is anecdotal and leans towards agent-over-files and MCP for power users, while the Zotero community also asks for built-in AI. No Reddit threads were retrievable, so this is not a measured preference.

### Cited Findings
- A Zotero forum thread asks what Zotero's AI strategy is; one commenter argues leaving it to plugins risks Zotero falling behind AI-native tools, another notes the large number of AI plugins as a drawback — [thread](https://forums.zotero.org/discussion/comment/516275/), [comment](https://forums.zotero.org/discussion/comment/514084/)
- A user with about 9,000 Zotero entries built a Claude Code skill over 54yyyu/zotero-mcp; code-execution processing cut tokens per search from about 2,372 to about 582; works only in Claude Code — [Zotero forum](https://forums.zotero.org/discussion/comment/512592/)
- A forum post titled "Agentic Zotero + AI: Why One Connector Is Never Enough" argues for combining connectors; content not read — [thread](https://forums.zotero.org/discussion/133202/)
- Ask HN: LLMs helping you read papers and books, with a poster imagining a book you can question; replies not retrieved — [HN](https://hn.svelte.dev/item/47023094)
- Kindle shipped in-book Q&A that authors cannot opt out of, which drew controversy — [MacRumors](https://www.macrumors.com/2025/12/15/kindle-app-ios-gains-in-book-ai-chatbot/)
- NotebookLM love and hate: complaints about source caps and weak export (above); Audio Overview quality said to be more superficial per one blog — [superlore](https://superlore.ai/blog/notebooklm-limits-workarounds)

### Inferences
- Both demands exist; they are compatible if the library is plain files with an MCP or folder interface, and a light in-reader "ask this book" on top.

### Gaps
- No Reddit (r/PhD, r/Zotero, r/ObsidianMD, r/notebooklm) thread was retrieved, so no direct user quotes are included.

## MCP servers and agent integrations

### Takeaway
Every library system has multiple community MCP servers; only Readwise's is official. Quality varies and write access is the dividing line.

### Cited Findings
- Zotero: 54yyyu/zotero-mcp (PyPI zotero-mcp-server, MIT, local API needs Zotero 7+, optional semantic search) — [GitHub](https://github.com/54yyyu/zotero-mcp); kujenga/zotero-mcp — [GitHub](https://github.com/kujenga/zotero-mcp); kaliaboi/mcp-zotero (Zotero cloud API key) — [GitHub](https://github.com/kaliaboi/mcp-zotero); cookjohn/zotero-mcp (plugin plus Streamable HTTP, port 23120, write access via Zotero JS API) — [README](https://raw.githubusercontent.com/cookjohn/zotero-mcp/main/README.md); a hosted "MCP for Zotero" service with some reported OAuth errors — [forum](https://forums.zotero.org/discussion/comment/508669/)
- A forum commenter says 54yyyu/zotero-mcp is read-only via the Web API while the cookjohn plugin version has write access — [forum](https://forums.zotero.org/discussion/comment/512592/)
- Calibre: thek3nger/calibre-mcp (wraps calibredb via Content Server, no authentication), FaceDeer/calibre_full_mcp_server (alpha, granular permissions), trieloff/calibre-mcp (Apache 2.0, read-oriented), others — [thek3nger](https://github.com/thek3nger/calibre-mcp), [FaceDeer](https://github.com/FaceDeer/calibre_full_mcp_server/), [trieloff](https://github.com/trieloff/calibre-mcp)
- Obsidian: bitbonsai/mcpvault (direct vault path via npx), Vasallo94/obsidian-mcp-server (optional semantic search), Local REST API variants, iansinnott/obsidian-claude-code-mcp (in-app plugin) — [mcpvault](https://raw.githubusercontent.com/bitbonsai/mcpvault/main/README.md), [Vasallo94](https://mcpservers.org/servers/Vasallo94/obsidian-mcp-server), [iansinnott](https://mcpservers.org/servers/iansinnott/obsidian-claude-code-mcp)
- Readwise: official hosted MCP (above); older Readwise-only server reported as being deprecated; community servers exist — [docs](https://docs.readwise.io/tools/mcp), [community](https://github.com/IAmAlexander/readwise-mcp)

### Inferences
- A Leafdesk MCP or plain folder layout would join a crowded field; the differentiator would be one library for books, papers and notes with write-safe access.

### Gaps
- Maintenance status, stars and licences were not verified for most repos.

## Pricing table (USD)

### Takeaway
Only NotebookLM limits (Google) and Readwise (vendor page) were read from primary sources; all other prices are from aggregators and conflict, so treat them as unverified.

### Cited Findings
Checked 2026-12-12 unless noted.

| Tool | Price | Status | Source |
|---|---|---|---|
| NotebookLM / Gemini Notebook | Free (100 notebooks, 50 sources); bundled in Google AI Plus $4.99, Pro $19.99, Ultra from $99.99 per month | Prices unverified (secondary); limits verified | [Google](https://support.google.com/notebooklm/answer/16213268?hl=en), [saascrmreview](https://saascrmreview.com/notebooklm-pricing/) |
| Readwise (Reader plus Highlights) | $9.99 per month billed yearly; Reader-only $7.99; Highlights-only $7.99; 30-day trial; Ghostreader included | Verified | [Readwise](https://readwise.io/pricing/reader) |
| Elicit | Plus $12 per month or $120 per year (help center); Pro $39 to $75 per user per month across sources | Plus from vendor snippet; Pro unverified | [Elicit help](https://support.elicit.com/en/articles/8670209), [activepieces](https://www.activepieces.com/blog/elicit-pricing-2026-plans-costs-and-usage-limits) |
| Consensus | Free; Pro $12 per user per month (one aggregator, Oct 2026); other sources $6.99 to $10.99 | Unverified | [costbench](https://costbench.com/compare/consensus-vs-scite/) |
| Scite | $12 per month billed yearly, or custom | Unverified | [costbench](https://costbench.com/compare/consensus-vs-scite/) |
| SciSpace | Premium $20 per month; free tier | Unverified | [Capterra](https://www.capterra.com/p/178127/Scispace/pricing/) |
| Paperguide | Free; Plus $12; Pro $24 per month annual | Unverified | [Paperguide blog](https://paperguide.ai/blog/consensus-alternatives/) |
| Undermind | Free; Pro $16 per month annual, $20 monthly | Unverified | [AI Agent Index](https://theaiagentindex.com/agents/litmaps) |
| Litmaps | Free to $10 per user per month | Unverified | [AI Agent Index](https://theaiagentindex.com/agents/litmaps) |
| ResearchRabbit | RR+ $10 per month annual (or $12.50 / $120 per year) | Unverified, sources conflict | [costbench](https://costbench.com/compare/litmaps-vs-research-rabbit/) |
| Connected Papers | $6 per month academic annual; $20 business | Unverified | [toolradar](https://toolradar.com/compare/researchrabbit-vs-connected-papers) |
| Humata | Student about $1.99, Expert about $9.99 per month | Unverified | [aisotools](https://aisotools.com/pricing/humata-ai) |
| ChatPDF | Conflicting ($5 to $19.99 per month) | Unverified | [softwares.com](https://www.softwares.com/software/chatpdf/pricing) |
| Scholarcy | About $4.99 per month; free tier | Unverified | [softwaresuggest](https://www.softwaresuggest.com/scholarcy/pricing) |
| Kindle Ask this Book | No separate price found (feature of the Kindle app) | Unverified | [MacRumors](https://www.macrumors.com/2025/12/15/kindle-app-ios-gains-in-book-ai-chatbot/) |
| Zotero MCP servers, Smart Connections, Khoj, AnythingLLM, Readest | Open source or free; model API costs extra for cloud LLMs | Licence confirmed only for 54yyyu/zotero-mcp (MIT), ReadAny (GPL-3.0) | [GitHub](https://github.com/54yyyu/zotero-mcp) |

### Inferences
- Paid hosted research tools cluster at $10 to $20 per month; Leafdesk's AI-adjacent value would be free local files plus the user's own AI subscription.

### Gaps
- Semantic Reader (free, Semantic Scholar) not verified. Perplexity, ChatGPT and Claude project pricing not researched. Official screenshots not collected for any tool.
