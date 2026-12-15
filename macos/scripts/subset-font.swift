// @author zhongzhaorui
import Foundation
import CoreGraphics
import CoreText

enum SubsetError: Error, CustomStringConvertible {
    case invalidArgs
    case decodeFailed(String)
    case missingTable(String, String)
    case invalidTable(String, String)
    case verifyFailed(String, String)

    var description: String {
        switch self {
        case .invalidArgs:
            return "Usage: subset-font.swift <in1.woff2> <out1.ttf> [<in2.woff2> <out2.ttf> ...]"
        case .decodeFailed(let path):
            return "Failed to decode font via CoreText: \(path)"
        case .missingTable(let tag, let path):
            return "Missing required SFNT table '\(tag)' in \(path)"
        case .invalidTable(let tag, let detail):
            return "Invalid SFNT table '\(tag)': \(detail)"
        case .verifyFailed(let path, let detail):
            return "Generated font verification failed for \(path): \(detail)"
        }
    }
}

@inline(__always)
func readU16(_ data: Data, _ offset: Int) -> UInt16 {
    (UInt16(data[offset]) << 8) | UInt16(data[offset + 1])
}

@inline(__always)
func readU32(_ data: Data, _ offset: Int) -> UInt32 {
    (UInt32(data[offset]) << 24)
        | (UInt32(data[offset + 1]) << 16)
        | (UInt32(data[offset + 2]) << 8)
        | UInt32(data[offset + 3])
}

@inline(__always)
func writeU16(_ out: inout Data, _ val: UInt16) {
    out.append(UInt8((val >> 8) & 0xff))
    out.append(UInt8(val & 0xff))
}

@inline(__always)
func writeU32(_ out: inout Data, _ val: UInt32) {
    out.append(UInt8((val >> 24) & 0xff))
    out.append(UInt8((val >> 16) & 0xff))
    out.append(UInt8((val >> 8) & 0xff))
    out.append(UInt8(val & 0xff))
}

@inline(__always)
func setU16(_ data: inout Data, _ offset: Int, _ val: UInt16) {
    data[offset] = UInt8((val >> 8) & 0xff)
    data[offset + 1] = UInt8(val & 0xff)
}

@inline(__always)
func setU32(_ data: inout Data, _ offset: Int, _ val: UInt32) {
    data[offset] = UInt8((val >> 24) & 0xff)
    data[offset + 1] = UInt8((val >> 16) & 0xff)
    data[offset + 2] = UInt8((val >> 8) & 0xff)
    data[offset + 3] = UInt8(val & 0xff)
}

func pad4(_ data: inout Data) {
    let rem = data.count & 3
    if rem != 0 {
        data.append(contentsOf: repeatElement(UInt8(0), count: 4 - rem))
    }
}

func sfntChecksum(_ data: Data) -> UInt32 {
    var padded = data
    pad4(&padded)
    var sum: UInt32 = 0
    var i = 0
    while i < padded.count {
        sum = sum &+ readU32(padded, i)
        i += 4
    }
    return sum
}

func fourCC(_ str: String) -> UInt32 {
    let utf8 = Array(str.utf8)
    precondition(utf8.count == 4)
    return (UInt32(utf8[0]) << 24)
        | (UInt32(utf8[1]) << 16)
        | (UInt32(utf8[2]) << 8)
        | UInt32(utf8[3])
}

func copyTable(_ font: CTFont, _ tag: String, _ path: String) throws -> Data {
    guard let cfData = CTFontCopyTable(font, CTFontTableTag(fourCC(tag)), []) else {
        throw SubsetError.missingTable(tag, path)
    }
    return cfData as Data
}

func optionalTable(_ font: CTFont, _ tag: String) -> Data? {
    CTFontCopyTable(font, CTFontTableTag(fourCC(tag)), []) as Data?
}

func glyphOffsetRange(loca: Data, gid: Int, longOffsets: Bool) throws -> Range<Int> {
    if longOffsets {
        let off = gid * 4
        guard off + 8 <= loca.count else {
            throw SubsetError.invalidTable("loca", "long offset out of range for gid \(gid)")
        }
        let start = Int(readU32(loca, off))
        let end = Int(readU32(loca, off + 4))
        guard start <= end else {
            throw SubsetError.invalidTable("loca", "descending offsets for gid \(gid)")
        }
        return start..<end
    } else {
        let off = gid * 2
        guard off + 4 <= loca.count else {
            throw SubsetError.invalidTable("loca", "short offset out of range for gid \(gid)")
        }
        let start = Int(readU16(loca, off)) * 2
        let end = Int(readU16(loca, off + 2)) * 2
        guard start <= end else {
            throw SubsetError.invalidTable("loca", "descending short offsets for gid \(gid)")
        }
        return start..<end
    }
}

/// Returns byte offsets (relative to glyph start) of component GID fields inside a composite glyph.
func compositeComponentOffsets(glyf: Data, range: Range<Int>) throws -> [(offsetInRecord: Int, oldGid: Int)] {
    guard range.count >= 10 else { return [] }
    let numContours = Int16(bitPattern: readU16(glyf, range.lowerBound))
    guard numContours < 0 else { return [] }

    var result: [(Int, Int)] = []
    var pos = range.lowerBound + 10
    while true {
        guard pos + 4 <= range.upperBound else {
            throw SubsetError.invalidTable("glyf", "truncated composite record")
        }
        let flags = readU16(glyf, pos)
        let componentGid = Int(readU16(glyf, pos + 2))
        result.append((pos + 2 - range.lowerBound, componentGid))
        pos += 4
        if (flags & 0x0001) != 0 {
            pos += 4 // ARG_1_AND_2_ARE_WORDS
        } else {
            pos += 2
        }
        if (flags & 0x0008) != 0 {
            pos += 2 // WE_HAVE_A_SCALE
        } else if (flags & 0x0040) != 0 {
            pos += 4 // WE_HAVE_AN_X_AND_Y_SCALE
        } else if (flags & 0x0080) != 0 {
            pos += 8 // WE_HAVE_A_TWO_BY_TWO
        }
        if (flags & 0x0020) == 0 {
            break // !MORE_COMPONENTS
        }
    }
    return result
}

func subsetFontToAsciiTTF(inputPath: String, outputPath: String) throws {
    let rawData = try Data(contentsOf: URL(fileURLWithPath: inputPath))
    guard let srcDesc = CTFontManagerCreateFontDescriptorFromData(rawData as CFData) else {
        throw SubsetError.decodeFailed(inputPath)
    }
    let srcFont = CTFontCreateWithFontDescriptor(srcDesc, 18.0, nil)

    var head = try copyTable(srcFont, "head", inputPath)
    var hhea = try copyTable(srcFont, "hhea", inputPath)
    var maxp = try copyTable(srcFont, "maxp", inputPath)
    let os2 = try copyTable(srcFont, "OS/2", inputPath)
    let hmtx = try copyTable(srcFont, "hmtx", inputPath)
    let loca = try copyTable(srcFont, "loca", inputPath)
    let glyf = try copyTable(srcFont, "glyf", inputPath)
    let nameTbl = try copyTable(srcFont, "name", inputPath)
    let origPost = try copyTable(srcFont, "post", inputPath)
    let gasp = optionalTable(srcFont, "gasp")

    guard head.count >= 54 else { throw SubsetError.invalidTable("head", "too small") }
    guard hhea.count >= 36 else { throw SubsetError.invalidTable("hhea", "too small") }
    guard maxp.count >= 6 else { throw SubsetError.invalidTable("maxp", "too small") }
    guard origPost.count >= 16 else { throw SubsetError.invalidTable("post", "too small") }

    let origNumGlyphs = Int(readU16(maxp, 4))
    let origNumHMetrics = Int(readU16(hhea, 34))
    let indexToLocFormat = Int16(bitPattern: readU16(head, 50))
    let longOffsets = indexToLocFormat != 0

    // Resolve ASCII U+0020..U+007E GIDs on the source font.
    let asciiStart = 0x0020
    let asciiEnd = 0x007E
    let asciiChars = (asciiStart...asciiEnd).map { UniChar($0) }
    var asciiOldGids = [CGGlyph](repeating: 0, count: asciiChars.count)
    _ = CTFontGetGlyphsForCharacters(srcFont, asciiChars, &asciiOldGids, asciiChars.count)

    // Collect keep GIDs: always start with 0 (.notdef), then ASCII GIDs, plus composite components recursively.
    var keepSet = Set<Int>([0])
    var keepOrder: [Int] = [0]
    var queue: [Int] = [0]

    for g in asciiOldGids {
        let gid = Int(g)
        if gid > 0 && gid < origNumGlyphs && keepSet.insert(gid).inserted {
            keepOrder.append(gid)
            queue.append(gid)
        }
    }

    var cursor = 0
    while cursor < queue.count {
        let gid = queue[cursor]
        cursor += 1
        let range = try glyphOffsetRange(loca: loca, gid: gid, longOffsets: longOffsets)
        guard range.upperBound <= glyf.count else {
            throw SubsetError.invalidTable("glyf", "range exceeds glyf table")
        }
        let components = try compositeComponentOffsets(glyf: glyf, range: range)
        for (_, compGid) in components {
            if compGid >= 0 && compGid < origNumGlyphs && keepSet.insert(compGid).inserted {
                keepOrder.append(compGid)
                queue.append(compGid)
            }
        }
    }

    var oldToNew = [Int: UInt16](minimumCapacity: keepOrder.count)
    for (newIdx, oldGid) in keepOrder.enumerated() {
        oldToNew[oldGid] = UInt16(newIdx)
    }
    let newGlyphCount = keepOrder.count

    // 1. Build new glyf & long loca tables.
    var newGlyf = Data()
    var newLoca = Data()
    for oldGid in keepOrder {
        writeU32(&newLoca, UInt32(newGlyf.count))
        let range = try glyphOffsetRange(loca: loca, gid: oldGid, longOffsets: longOffsets)
        if !range.isEmpty {
            var record = Data(glyf[range])
            let components = try compositeComponentOffsets(glyf: glyf, range: range)
            for (offsetInRecord, compOldGid) in components {
                guard let compNewGid = oldToNew[compOldGid] else {
                    throw SubsetError.invalidTable("glyf", "unmapped component gid \(compOldGid)")
                }
                setU16(&record, offsetInRecord, compNewGid)
            }
            pad4(&record)
            newGlyf.append(record)
        }
    }
    writeU32(&newLoca, UInt32(newGlyf.count))

    // 2. Build new hmtx.
    var newHmtx = Data()
    let lastAdvanceOffset = max(0, (origNumHMetrics - 1) * 4)
    let fallbackAdvance = lastAdvanceOffset + 2 <= hmtx.count ? readU16(hmtx, lastAdvanceOffset) : 0
    for oldGid in keepOrder {
        let advance: UInt16
        let lsb: UInt16
        if oldGid < origNumHMetrics {
            let base = oldGid * 4
            guard base + 4 <= hmtx.count else {
                throw SubsetError.invalidTable("hmtx", "truncated metric for gid \(oldGid)")
            }
            advance = readU16(hmtx, base)
            lsb = readU16(hmtx, base + 2)
        } else {
            let lsbOff = origNumHMetrics * 4 + (oldGid - origNumHMetrics) * 2
            guard lsbOff + 2 <= hmtx.count else {
                throw SubsetError.invalidTable("hmtx", "truncated lsb for gid \(oldGid)")
            }
            advance = fallbackAdvance
            lsb = readU16(hmtx, lsbOff)
        }
        writeU16(&newHmtx, advance)
        writeU16(&newHmtx, lsb)
    }

    // 3. Build cmap format 4 subtable for U+0020..U+007E.
    var newCmap = Data()
    let glyphIdArray = asciiOldGids.map { oldToNew[Int($0)] ?? 0 }
    let segCount = 2
    let segCountX2 = UInt16(segCount * 2)
    let subtableLen = UInt16(16 + 4 * segCount * 2 + glyphIdArray.count * 2)
    // cmap header (version=0, numTables=2)
    writeU16(&newCmap, 0)
    writeU16(&newCmap, 2)
    writeU16(&newCmap, 0); writeU16(&newCmap, 3); writeU32(&newCmap, 20)
    writeU16(&newCmap, 3); writeU16(&newCmap, 1); writeU32(&newCmap, 20)
    // format 4 header
    writeU16(&newCmap, 4)
    writeU16(&newCmap, subtableLen)
    writeU16(&newCmap, 0) // language
    writeU16(&newCmap, segCountX2)
    writeU16(&newCmap, 4) // searchRange = 2 * 2^floor(log2(2))
    writeU16(&newCmap, 1) // entrySelector = log2(2)
    writeU16(&newCmap, 0) // rangeShift = 4 - 4
    // endCode[2]
    writeU16(&newCmap, UInt16(asciiEnd))
    writeU16(&newCmap, 0xFFFF)
    // reservedPad
    writeU16(&newCmap, 0)
    // startCode[2]
    writeU16(&newCmap, UInt16(asciiStart))
    writeU16(&newCmap, 0xFFFF)
    // idDelta[2]
    writeU16(&newCmap, 0)
    writeU16(&newCmap, 1)
    // idRangeOffset[2]
    writeU16(&newCmap, 4) // 2 * (segCount - 0) -> points straight to glyphIdArray[0]
    writeU16(&newCmap, 0)
    // glyphIdArray
    for gid in glyphIdArray {
        writeU16(&newCmap, gid)
    }

    // 4. Update head, hhea, maxp, post.
    setU32(&head, 8, 0) // checkSumAdjustment cleared prior to whole-font checksum
    setU16(&head, 50, 1) // long loca offsets
    setU16(&hhea, 34, UInt16(newGlyphCount))
    setU16(&maxp, 4, UInt16(newGlyphCount))

    var newPost = Data(repeating: 0, count: 32)
    setU32(&newPost, 0, 0x00030000) // Version 3.0 (no glyph name strings)
    newPost.replaceSubrange(4..<16, with: origPost[4..<16])

    var tables: [(tag: String, data: Data)] = [
        ("OS/2", os2),
        ("cmap", newCmap),
        ("glyf", newGlyf),
        ("head", head),
        ("hhea", hhea),
        ("hmtx", newHmtx),
        ("loca", newLoca),
        ("maxp", maxp),
        ("name", nameTbl),
        ("post", newPost),
    ]
    if let gasp {
        tables.append(("gasp", gasp))
    }
    tables.sort { $0.tag < $1.tag }

    // 5. Assemble SFNT container.
    let numTables = tables.count
    var maxPow2 = 1
    var entrySelector = 0
    while maxPow2 * 2 <= numTables {
        maxPow2 *= 2
        entrySelector += 1
    }
    let searchRange = UInt16(maxPow2 * 16)
    let rangeShift = UInt16(numTables * 16 - Int(searchRange))

    var out = Data()
    writeU32(&out, 0x00010000) // TrueType sfntVersion
    writeU16(&out, UInt16(numTables))
    writeU16(&out, searchRange)
    writeU16(&out, UInt16(entrySelector))
    writeU16(&out, rangeShift)

    var dataOffset = 12 + numTables * 16
    var headOffsetInFile = -1
    var tableRecords: [(tag: String, checksum: UInt32, offset: Int, length: Int, padded: Data)] = []
    for (tag, rawTbl) in tables {
        var padded = rawTbl
        pad4(&padded)
        if tag == "head" {
            headOffsetInFile = dataOffset
        }
        tableRecords.append((tag, sfntChecksum(rawTbl), dataOffset, rawTbl.count, padded))
        dataOffset += padded.count
    }

    for rec in tableRecords {
        writeU32(&out, fourCC(rec.tag))
        writeU32(&out, rec.checksum)
        writeU32(&out, UInt32(rec.offset))
        writeU32(&out, UInt32(rec.length))
    }
    for rec in tableRecords {
        out.append(rec.padded)
    }

    if headOffsetInFile >= 0 {
        let totalSum = sfntChecksum(out)
        setU32(&out, headOffsetInFile + 8, 0xB1B0AFBA &- totalSum)
    }

    let outURL = URL(fileURLWithPath: outputPath)
    try FileManager.default.createDirectory(at: outURL.deletingLastPathComponent(), withIntermediateDirectories: true)
    try out.write(to: outURL, options: .atomic)

    // 6. CoreText round-trip self-validation.
    guard let outDesc = CTFontManagerCreateFontDescriptorFromData(out as CFData) else {
        throw SubsetError.verifyFailed(outputPath, "CoreText could not load output TTF")
    }
    let outFont = CTFontCreateWithFontDescriptor(outDesc, 18.0, nil)
    let outCount = CTFontGetGlyphCount(outFont)
    guard outCount == newGlyphCount else {
        throw SubsetError.verifyFailed(outputPath, "glyph count \(outCount) != expected \(newGlyphCount)")
    }

    let checkChars = Array("0123456789+".utf16)
    var srcCheckGids = [CGGlyph](repeating: 0, count: checkChars.count)
    var outCheckGids = [CGGlyph](repeating: 0, count: checkChars.count)
    _ = CTFontGetGlyphsForCharacters(srcFont, checkChars, &srcCheckGids, checkChars.count)
    _ = CTFontGetGlyphsForCharacters(outFont, checkChars, &outCheckGids, checkChars.count)

    var srcAdvances = [CGSize](repeating: .zero, count: checkChars.count)
    var outAdvances = [CGSize](repeating: .zero, count: checkChars.count)
    _ = CTFontGetAdvancesForGlyphs(srcFont, .horizontal, &srcCheckGids, &srcAdvances, checkChars.count)
    _ = CTFontGetAdvancesForGlyphs(outFont, .horizontal, &outCheckGids, &outAdvances, checkChars.count)

    for i in 0..<checkChars.count {
        if srcCheckGids[i] != 0 && outCheckGids[i] == 0 {
            throw SubsetError.verifyFailed(outputPath, "missing glyph for char index \(i)")
        }
        if abs(srcAdvances[i].width - outAdvances[i].width) > 0.05 {
            throw SubsetError.verifyFailed(
                outputPath,
                "advance mismatch at char index \(i): \(outAdvances[i].width) vs \(srcAdvances[i].width)"
            )
        }
    }
}

do {
    let args = Array(CommandLine.arguments.dropFirst())
    guard !args.isEmpty, args.count % 2 == 0 else {
        throw SubsetError.invalidArgs
    }
    var i = 0
    while i < args.count {
        try subsetFontToAsciiTTF(inputPath: args[i], outputPath: args[i + 1])
        i += 2
    }
} catch {
    fputs("[subset-font] \(error)\n", stderr)
    exit(1)
}
