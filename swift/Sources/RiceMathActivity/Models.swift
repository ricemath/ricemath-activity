// Copyright (c) 2026 Kevin J. Rice
import CRiceMathActivity

/// The scalar types of the library: `Double` and `Float`.
public typealias Scalar = BinaryFloatingPoint & Sendable

/// Interaction coefficients: `a` and `e` have no unit, `b` is in K, `f` is in 1/K.
public struct Interaction<T: Scalar>: Sendable {
    public var n: Int
    public var a: [T]
    public var b: [T]
    public var e: [T]
    public var f: [T]

    /// Make a table of `n` components. An empty array means that the coefficient is absent.
    public init(n: Int, a: [T] = [], b: [T] = [], e: [T] = [], f: [T] = []) {
        self.n = n
        self.a = a
        self.b = b
        self.e = e
        self.f = f
    }
}

/// An NRTL model: an interaction table and the `alpha` table.
public struct Nrtl<T: Scalar>: Sendable {
    public var tau: Interaction<T>
    public var alpha: [T]

    /// Make an NRTL model.
    public init(tau: Interaction<T>, alpha: [T]) {
        self.tau = tau
        self.alpha = alpha
    }
}

/// A UNIQUAC model: an interaction table and the `r` and `q` values.
public struct Uniquac<T: Scalar>: Sendable {
    public var tau: Interaction<T>
    public var r: [T]
    public var q: [T]

    /// Make a UNIQUAC model.
    public init(tau: Interaction<T>, r: [T], q: [T]) {
        self.tau = tau
        self.r = r
        self.q = q
    }
}

/// A regular solution model: molar volumes in m^3/mol, solubility parameters in Pa^(1/2).
public struct Regular<T: Scalar>: Sendable {
    public var v: [T]
    public var delta: [T]

    /// Make a regular solution model.
    public init(v: [T], delta: [T]) {
        self.v = v
        self.delta = delta
    }
}

/// The group data of a UNIFAC model.
public struct Groups<T: Scalar>: Sendable {
    public var n: Int
    public var m: Int
    public var r: [T]
    public var q: [T]
    public var main: [Int]
    public var nu: [T]

    /// Make the group data of `n` components and `m` groups.
    public init(n: Int, m: Int, r: [T], q: [T], main: [Int], nu: [T]) {
        self.n = n
        self.m = m
        self.r = r
        self.q = q
        self.main = main
        self.nu = nu
    }
}

/// A UNIFAC model (also for Dortmund UNIFAC): group data and the interaction table.
public struct Unifac<T: Scalar>: Sendable {
    public var groups: Groups<T>
    public var psi: Interaction<T>

    /// Make a UNIFAC model.
    public init(groups: Groups<T>, psi: Interaction<T>) {
        self.groups = groups
        self.psi = psi
    }
}

/// A bubble or dew pressure result: the pressure and the other phase fractions.
public struct Pressure<T: Scalar>: Sendable {
    public var pressure: T
    public var fractions: [T]
}

/// An input with a standard deviation. Use a standard deviation of 0 for an exact input.
public struct Measured<T: Scalar>: Sendable {
    public var value: T
    public var stdDev: T

    /// Make a measured input.
    public init(_ value: T, stdDev: T = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A result with a standard deviation and its note.
public struct MeasuredResult<T: Scalar>: Sendable {
    public var value: T
    public var stdDev: T
    /// The raw note: 0 for nothing, else kind + 256 * (input position + 1).
    public var note: Int32
    /// The partial derivatives of the value for each real input; empty for the overload form.
    public var gradient: [T]

    /// True when the result has a value (the note is not `unavailable`).
    public var isAvailable: Bool { note & 255 != Int32(RM_ACTIVITY_NOTE_UNAVAILABLE) }
    /// True when an input is within 2 standard deviations of its limit.
    public var isNearLimit: Bool { note & 255 == Int32(RM_ACTIVITY_NOTE_NEAR_LIMIT) }
    /// The text of the note, or an empty text when there is no note.
    public var noteDescription: String { note == 0 ? "" : noteText(note) }
}

extension Arena {
    func table(_ model: Interaction<Double>) -> rm_activity_interaction {
        rm_activity_interaction(
            n: model.n, a: input(model.a), a_len: model.a.count, b: input(model.b),
            b_len: model.b.count, e: input(model.e), e_len: model.e.count,
            f: input(model.f), f_len: model.f.count)
    }

    func table(_ model: Interaction<Float>) -> rm_activity_interaction_f32 {
        rm_activity_interaction_f32(
            n: model.n, a: input(model.a), a_len: model.a.count, b: input(model.b),
            b_len: model.b.count, e: input(model.e), e_len: model.e.count,
            f: input(model.f), f_len: model.f.count)
    }

    func groupTable(_ model: Groups<Double>) -> rm_activity_groups {
        rm_activity_groups(
            n: model.n, m: model.m, r: input(model.r), r_len: model.r.count,
            q: input(model.q), q_len: model.q.count, main: input(model.main),
            main_len: model.main.count, nu: input(model.nu), nu_len: model.nu.count)
    }

    func groupTable(_ model: Groups<Float>) -> rm_activity_groups_f32 {
        rm_activity_groups_f32(
            n: model.n, m: model.m, r: input(model.r), r_len: model.r.count,
            q: input(model.q), q_len: model.q.count, main: input(model.main),
            main_len: model.main.count, nu: input(model.nu), nu_len: model.nu.count)
    }

    func model(_ model: Interaction<Double>) -> UnsafePointer<rm_activity_interaction> {
        input([table(model)])
    }

    func model(_ model: Interaction<Float>) -> UnsafePointer<rm_activity_interaction_f32> {
        input([table(model)])
    }

    func model(_ model: Nrtl<Double>) -> UnsafePointer<rm_activity_nrtl> {
        input([rm_activity_nrtl(tau: table(model.tau), alpha: input(model.alpha),
                                alpha_len: model.alpha.count)])
    }

    func model(_ model: Nrtl<Float>) -> UnsafePointer<rm_activity_nrtl_f32> {
        input([rm_activity_nrtl_f32(tau: table(model.tau), alpha: input(model.alpha),
                                    alpha_len: model.alpha.count)])
    }

    func model(_ model: Uniquac<Double>) -> UnsafePointer<rm_activity_uniquac> {
        input([rm_activity_uniquac(tau: table(model.tau), r: input(model.r), r_len: model.r.count,
                                   q: input(model.q), q_len: model.q.count)])
    }

    func model(_ model: Uniquac<Float>) -> UnsafePointer<rm_activity_uniquac_f32> {
        input([rm_activity_uniquac_f32(tau: table(model.tau), r: input(model.r),
                                       r_len: model.r.count, q: input(model.q),
                                       q_len: model.q.count)])
    }

    func model(_ model: Regular<Double>) -> UnsafePointer<rm_activity_regular> {
        input([rm_activity_regular(v: input(model.v), v_len: model.v.count,
                                   delta: input(model.delta), delta_len: model.delta.count)])
    }

    func model(_ model: Regular<Float>) -> UnsafePointer<rm_activity_regular_f32> {
        input([rm_activity_regular_f32(v: input(model.v), v_len: model.v.count,
                                       delta: input(model.delta), delta_len: model.delta.count)])
    }

    func model(_ model: Unifac<Double>) -> UnsafePointer<rm_activity_unifac> {
        input([rm_activity_unifac(groups: groupTable(model.groups), psi: table(model.psi))])
    }

    func model(_ model: Unifac<Float>) -> UnsafePointer<rm_activity_unifac_f32> {
        input([rm_activity_unifac_f32(groups: groupTable(model.groups), psi: table(model.psi))])
    }
}
