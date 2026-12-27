// Copyright (c) 2026 Kevin J. Rice
import Foundation
import RiceMathActivity

/// The root folder of the repository, found from the place of this file.
let repoRoot: URL = {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<5 { url.deleteLastPathComponent() }
    return url
}()

enum ReplayFailure: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self {
        case .message(let text): return text
        }
    }
}

/// Read a text file of the repository; a missing file is a failure.
func readText(_ path: String) throws -> String {
    let url = repoRoot.appendingPathComponent(path)
    do {
        return try String(contentsOf: url, encoding: .utf8)
    } catch {
        throw ReplayFailure.message("cannot read \(url.path): \(error)")
    }
}

/// Decode the numbers of a reference row: hex bit patterns, or "-" for none.
func decodeBits(_ text: String) -> [Double] {
    if text == "-" { return [] }
    return text.split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16) ?? 0) }
}

/// Reads the input slots of one reference call.
final class Cursor {
    let values: [Double]
    var position = 0

    init(_ text: String) { values = decodeBits(text) }

    var atEnd: Bool { position == values.count }

    func next() -> Double {
        defer { position += 1 }
        return position < values.count ? values[position] : .nan
    }

    func scalar<T: Scalar>() -> T { T(next()) }

    func raw() -> [Double] {
        let length = Int(next())
        defer { position += length }
        return Array(values[position..<min(position + length, values.count)])
    }

    func array<T: Scalar>() -> [T] { raw().map { T($0) } }

    func rest<T: Scalar>() -> [T] {
        defer { position = values.count }
        return values[position...].map { T($0) }
    }

    func interaction<T: Scalar>() -> Interaction<T> {
        let n = Int(next())
        let a: [T] = array()
        let b: [T] = array()
        let e: [T] = array()
        let f: [T] = array()
        return Interaction(n: n, a: a, b: b, e: e, f: f)
    }

    func nrtl<T: Scalar>() -> Nrtl<T> {
        let tau: Interaction<T> = interaction()
        return Nrtl(tau: tau, alpha: array())
    }

    func uniquac<T: Scalar>() -> Uniquac<T> {
        let r: [T] = array()
        let q: [T] = array()
        return Uniquac(tau: interaction(), r: r, q: q)
    }

    func regular<T: Scalar>() -> Regular<T> {
        let v: [T] = array()
        return Regular(v: v, delta: array())
    }

    func unifac<T: Scalar>() -> Unifac<T> {
        let n = Int(next())
        let m = Int(next())
        let r: [T] = array()
        let q: [T] = array()
        let main = raw().map { Int($0) }
        let nu: [T] = array()
        return Unifac(groups: Groups(n: n, m: m, r: r, q: q, main: main, nu: nu), psi: interaction())
    }

    func expectSlot() throws {
        if next() != 0 { throw ReplayFailure.message("unknown callback slot") }
    }
}

/// The names of the C functions in the headers, read when the test runs.
func headerNames() throws -> [String] {
    var names: [String] = []
    for file in ["capi/include/ricemath_activity.h", "capi/include/ricemath_activity_uncertain.h"] {
        for line in try readText(file).split(separator: "\n") {
            guard line.hasPrefix("int32_t rm_activity_") || line.hasPrefix("const char *rm_activity_"),
                  let open = line.firstIndex(of: "("),
                  let start = line.range(of: "rm_activity_")?.lowerBound
            else { continue }
            names.append(String(line[start..<open]))
        }
    }
    return names
}

/// The text of every source file of the wrapper.
func wrapperSource() throws -> String {
    let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathActivity")
    let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
    return try files.filter { $0.hasSuffix(".swift") }.sorted()
        .map { try readText("swift/Sources/RiceMathActivity/\($0)") }.joined(separator: "\n")
}

/// The C names with no call in the wrapper and no line in the table of omitted functions.
func missingNames(_ names: [String], source: String, omitted: String) -> [String] {
    let listed = Set(omitted.split(separator: "\n").filter { !$0.hasPrefix("#") }
        .compactMap { $0.split(separator: "\t").first.map(String.init) })
    return names.filter { name in
        !source.contains("\(name)(") || false
    }.filter { !listed.contains($0) }
}

/// The public function names of the wrapper.
func publicFunctionNames(_ source: String) -> Set<String> {
    var names = Set<String>()
    for line in source.split(separator: "\n") where line.hasPrefix("public func ") {
        let rest = line.dropFirst("public func ".count)
        if let open = rest.firstIndex(of: "(") { names.insert(String(rest[..<open])) }
    }
    return names
}
