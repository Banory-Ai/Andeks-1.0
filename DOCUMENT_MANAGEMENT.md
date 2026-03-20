# Document Management Guide

Complete guide for adding, removing, and managing documents in your Lemantiq index.

## 🎯 Quick Reference

| Action | Command | Time |
|--------|---------|------|
| Add document | `lemantiq insert file.pdf index.lemantiq` | < 0.5s |
| Remove document | `lemantiq delete "path" index.lemantiq` | < 0.01s |
| Apply changes | `lemantiq consolidate index.lemantiq` | 2-5s |
| Check index | `lemantiq check index.lemantiq` | < 1s |

## 📥 Adding Documents

### Single Document

```bash
# Add a PDF to the index
.\target\release\lemantiq.exe insert document.pdf index.lemantiq
```

**What happens**:
1. PDF is extracted with PyMuPDF (~0.15s)
2. Text is chunked intelligently (~0.05s)
3. Chunks are embedded (~0.1s for 10-15 chunks)
4. Vectors are appended to `.delta` file (~0.01s)

**Total time**: < 0.5s per document

### Multiple Documents

**Option 1: Loop (Simple)**
```powershell
# Windows PowerShell
Get-ChildItem new_docs\*.pdf | ForEach-Object {
    .\target\release\lemantiq.exe insert $_.FullName index.lemantiq
}
```

**Option 2: Batch Extract + Rebuild (Faster for many files)**
```bash
# 1. Extract all new PDFs
python tools\extract_smart.py new_docs\ new_segments.jsonl

# 2. Append to existing JSONL
cat pdf-segments.jsonl new_segments.jsonl > combined.jsonl

# 3. Rebuild index
.\target\release\lemantiq.exe build-json combined.jsonl index.lemantiq
```

### Automatic Insertion Script

Use the provided `insert-auto.ps1`:

```powershell
# Watch a folder and auto-insert new PDFs
.\insert-auto.ps1 -WatchFolder "C:\Documents\Inbox"
```

## 🗑️ Removing Documents

### Find the Document Path

First, find the exact path stored in the index:

```bash
# Search for the document
.\target\release\lemantiq.exe search "document name" index.lemantiq

# Output shows the exact path:
# 1. 0.823 – C:\Users\xxx\docs\rapport_2024.pdf
#    ...
```

### Delete the Document

```bash
# Use the EXACT path from search results
.\target\release\lemantiq.exe delete "C:\Users\xxx\docs\rapport_2024.pdf" index.lemantiq
```

**Important**: The path must match **exactly** (case-sensitive, full path).

### What Happens (Soft-Delete)

1. Document is marked as deleted in `.delta` file (instant)
2. Search automatically filters out deleted documents
3. Document is NOT physically removed yet
4. Run `consolidate` to permanently remove

**Advantages**:
- ✅ Instant deletion (< 0.01s)
- ✅ No HNSW rebuild needed
- ✅ Reversible before consolidation

## 🔄 Consolidation

### When to Consolidate

Consolidate after:
- Adding 50+ documents
- Deleting documents (to free space)
- Before deployment
- Weekly/monthly maintenance

### How to Consolidate

```bash
.\target\release\lemantiq.exe consolidate index.lemantiq
```

**What happens**:
1. Loads main index into memory
2. Applies all delta changes (inserts + deletes)
3. Rebuilds BM25 index
4. Saves consolidated index
5. Deletes `.delta` file

**Time**: 2-5s for 10k vectors, ~30s for 100k vectors

**Result**:
- Deleted documents are permanently removed
- Inserted documents are merged into main index
- Index is optimized and compacted

## 📊 Workflow Examples

### Daily Workflow (Law Firm)

```bash
# Morning: Add new case files
.\target\release\lemantiq.exe insert case_2024_123.pdf index.lemantiq
.\target\release\lemantiq.exe insert contract_final.pdf index.lemantiq

# During day: Search as needed
.\lemantiq-repl.ps1 -Hybrid

# Evening: No consolidation needed (delta is fast)
```

### Weekly Maintenance

```bash
# Friday evening: Consolidate the week's changes
.\target\release\lemantiq.exe consolidate index.lemantiq

# Verify index integrity
.\target\release\lemantiq.exe check index.lemantiq
```

### Bulk Import

```bash
# 1. Extract all PDFs
python tools\extract_smart.py archive\ archive.jsonl

# 2. Build new index
.\target\release\lemantiq.exe build-json archive.jsonl archive.lemantiq

# 3. Merge with existing (manual)
# Keep both indices separate, or rebuild combined
```

## 🔍 Checking Index Status

### Check Integrity

```bash
.\target\release\lemantiq.exe check index.lemantiq
```

**Output**:
```
✅ Index valide : 5234 documents, 52341 chunks
```

### View Delta Status

```bash
# Check if delta file exists
ls index.lemantiq.delta

# If exists, it contains pending changes
```

### Export Document List

```bash
# Export all chunks from a specific document
.\target\release\lemantiq.exe export-file "PATTERN" index.lemantiq -o export.csv
```

## 🛠️ Advanced Operations

### Rebuild Index from Scratch

If index is corrupted or you want a fresh start:

```bash
# 1. Backup existing index
copy index.lemantiq index.lemantiq.backup

# 2. Rebuild from JSONL
.\target\release\lemantiq.exe build-json pdf-segments.jsonl index.lemantiq

# 3. Delete old delta
del index.lemantiq.delta
```

### Merge Two Indices

```bash
# 1. Export both to JSONL (if you have them)
# 2. Combine JSONL files
cat index1.jsonl index2.jsonl > combined.jsonl

# 3. Build new index
.\target\release\lemantiq.exe build-json combined.jsonl merged.lemantiq
```

### Incremental Backup

```bash
# Backup main index
copy index.lemantiq backup\index_2024-12-03.lemantiq

# Backup delta (if exists)
copy index.lemantiq.delta backup\index_2024-12-03.lemantiq.delta
```

## 📁 File Structure

```
your_project/
├── index.lemantiq          # Main index (compressed)
├── index.lemantiq.delta    # Pending changes (optional)
├── pdf-segments.jsonl      # Source data (keep for rebuild)
└── documents/              # Your PDF files
```

## ⚠️ Important Notes

### Path Matching

**Delete requires EXACT path**:
```bash
# ❌ Wrong (relative path)
.\target\release\lemantiq.exe delete "document.pdf" index.lemantiq

# ✅ Correct (full path as stored)
.\target\release\lemantiq.exe delete "C:\Users\xxx\docs\document.pdf" index.lemantiq
```

**Tip**: Always search first to get the exact path.

### Delta File

- **Append-only**: Delta grows with each insert/delete
- **Automatic loading**: Search loads delta automatically
- **Consolidate to clean**: Run `consolidate` to merge and optimize

### HNSW Rebuild

- **On load**: HNSW is rebuilt in memory when loading index
- **Time**: ~30s for 55k vectors
- **Solution**: Use REPL mode to load once, search many times

### Concurrent Access

**Not supported**: Don't run multiple `insert` commands simultaneously.

**Workaround**: Queue insertions or use file locking.

## 🐛 Troubleshooting

### "Document not found" when deleting

**Cause**: Path doesn't match exactly

**Solution**:
```bash
# 1. Search to find exact path
.\target\release\lemantiq.exe search "partial name" index.lemantiq

# 2. Copy the EXACT path from results
# 3. Use that path in delete command
```

### Delta file keeps growing

**Cause**: Not consolidating regularly

**Solution**:
```bash
# Consolidate to merge delta into main index
.\target\release\lemantiq.exe consolidate index.lemantiq
```

### Deleted documents still appear

**Cause**: Using old index without delta

**Solution**:
- Ensure `.delta` file is in same directory as index
- Or run `consolidate` to permanently remove

### Insert fails with "extraction error"

**Cause**: PDF is corrupted or scanned (no text)

**Solution**:
- Verify PDF opens correctly
- Check if PDF contains selectable text
- Scanned PDFs require OCR (not currently supported)

## 📚 See Also

- [INSERT_GUIDE.md](./INSERT_GUIDE.md) - Technical details
- [README.md](./README.md) - Main documentation
- [HYBRID_SEARCH.md](./HYBRID_SEARCH.md) - Search features
- [REPL_GUIDE.md](./REPL_GUIDE.md) - Interactive mode
