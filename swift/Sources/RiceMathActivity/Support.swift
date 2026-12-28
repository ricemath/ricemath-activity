// Copyright (c) 2026 Kevin J. Rice
import CRiceMathActivity

#if canImport(Glibc)
import Glibc
#elseif canImport(Darwin)
import Darwin
#endif

/// The kind of a rejected call.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case notConverged = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9

    /// The name of the kind, as the C library writes it.
    public var name: String {
        switch self {
        case .badStdDev: return "bad_std_dev"
        case .badCorrelation: return "bad_correlation"
        case .unavailable: return "unavailable"
        default:
            guard let text = rm_activity_error_kind_name(rawValue) else { return "unknown_error" }
            return String(cString: text)
        }
    }

    /// Decode a C status code that you already have.
    public init(code: Int32) {
        self = ErrorKind(rawValue: rm_activity_error_kind(code)) ?? .unknownError
    }
}

/// The error that every rejected call throws.
public struct ActivityError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The C status code.
    public let code: Int32
    /// The zero-based position of the argument in the C parameter list, or nil.
    public let position: Int?
    /// The name of the input, or an empty text.
    public let field: String
    /// The reason, as text.
    public let reason: String

    /// Make an error from its parts.
    public init(kind: ErrorKind, field: String = "", reason: String = "") {
        self.kind = kind
        self.code = kind.rawValue
        self.position = nil
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: rm_activity_error_detail) {
        self.kind = ErrorKind(code: code)
        self.code = code
        self.position = code >= 256 ? Int(code >> 8) - 1 : nil
        self.field = textOf(detail.field)
        self.reason = textOf(detail.reason)
    }

    /// A one-line text of the error.
    public var description: String {
        "\(kind.name) field=\(field) reason=\(reason)"
    }
}

private func textOf<Storage>(_ storage: Storage) -> String {
    withUnsafeBytes(of: storage) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ status: Int32, _ detail: rm_activity_error_detail) throws {
    if status != 0 { throw ActivityError(code: status, detail: detail) }
}

/// The version of the C library.
public func version() -> String {
    String(cString: rm_activity_version())
}

/// The molar gas constant in J/(mol K).
public let gasConstant: Double = RM_ACTIVITY_GAS_CONSTANT

/// Memory that lives as long as one call.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    func input<Element>(_ values: [Element]) -> UnsafePointer<Element> {
        let pointer = UnsafeMutablePointer<Element>.allocate(capacity: max(values.count, 1))
        pointer.initialize(from: values, count: values.count)
        blocks.append(UnsafeMutableRawPointer(pointer))
        return UnsafePointer(pointer)
    }

    func output<Element>(_ count: Int, _ zero: Element) -> UnsafeMutablePointer<Element> {
        let pointer = UnsafeMutablePointer<Element>.allocate(capacity: max(count, 1))
        pointer.initialize(repeating: zero, count: max(count, 1))
        blocks.append(UnsafeMutableRawPointer(pointer))
        return pointer
    }

    deinit {
        for block in blocks { block.deallocate() }
    }
}

func array<Element>(_ pointer: UnsafeMutablePointer<Element>, _ count: Int) -> [Element] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

private final class CallbackBox<Scalar: Sendable> {
    let body: ([Scalar]) -> [Scalar]
    init(_ body: @escaping ([Scalar]) -> [Scalar]) { self.body = body }
}

private let callbackKey: pthread_key_t = {
    var key = pthread_key_t()
    pthread_key_create(&key, nil)
    return key
}()

private let trampoline64: rm_activity_callback = { values, count, out in
    guard let raw = pthread_getspecific(callbackKey), let values, let out else { return .nan }
    let box = Unmanaged<CallbackBox<Double>>.fromOpaque(raw).takeUnretainedValue()
    let result = box.body(Array(UnsafeBufferPointer(start: values, count: count)))
    guard result.count == count else { return .nan }
    for index in 0..<count { out[index] = result[index] }
    return 0
}

private let trampoline32: rm_activity_callback_f32 = { values, count, out in
    guard let raw = pthread_getspecific(callbackKey), let values, let out else { return .nan }
    let box = Unmanaged<CallbackBox<Float>>.fromOpaque(raw).takeUnretainedValue()
    let result = box.body(Array(UnsafeBufferPointer(start: values, count: count)))
    guard result.count == count else { return .nan }
    for index in 0..<count { out[index] = result[index] }
    return 0
}

private func scoped<Result>(_ box: UnsafeMutableRawPointer, _ run: () -> Result) -> Result {
    let previous = pthread_getspecific(callbackKey)
    pthread_setspecific(callbackKey, box)
    defer { pthread_setspecific(callbackKey, previous) }
    return run()
}

func withCallback<Result>(
    _ body: @escaping ([Double]) -> [Double],
    _ run: (rm_activity_callback) -> Result
) -> Result {
    let box = Unmanaged.passRetained(CallbackBox(body))
    defer { box.release() }
    return scoped(box.toOpaque()) { run(trampoline64) }
}

func withCallback<Result>(
    _ body: @escaping ([Float]) -> [Float],
    _ run: (rm_activity_callback_f32) -> Result
) -> Result {
    let box = Unmanaged.passRetained(CallbackBox(body))
    defer { box.release() }
    return scoped(box.toOpaque()) { run(trampoline32) }
}

func noteText(_ note: Int32) -> String {
    guard let text = rm_activity_note_text(note) else { return "" }
    return String(cString: text)
}

func flatten<Element: Scalar>(_ matrix: [[Element]]?, _ n: Int) throws -> [Element] {
    guard let matrix else { return [] }
    guard matrix.count == n, matrix.allSatisfy({ $0.count == n }) else {
        throw ActivityError(kind: .badCorrelation, field: "corr",
                            reason: "the correlation matrix must be n x n")
    }
    return matrix.flatMap { $0 }
}
