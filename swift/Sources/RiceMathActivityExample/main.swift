import RiceMathActivity

print(try margulesLnGamma(1.0, 1.0, 0.5))
print(try margulesGibbsExcess(1.0, 1.0, 0.5))
let result = try margulesGibbsExcess(Measured(1.0, stdDev: 0.01), Measured(1.0), Measured(0.5))
print("value=\(result.value) available=\(result.isAvailable)")
do {
    _ = try margulesGibbsExcess(1.0, 1.0, -0.1)
} catch let error as ActivityError {
    print("\(error.kind.name) field=\(error.field)")
}
