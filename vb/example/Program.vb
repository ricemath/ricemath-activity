' Copyright (c) 2026 Kevin J. Rice
Imports System
Imports RiceMath.Activity

Module Example
    Sub Main()
        Dim ln As Double() = ActivityApi.MargulesLnGamma(1.0, 1.0, 0.5)
        Console.WriteLine("[" & ln(0).ToString() & ", " & ln(1).ToString() & "]")
        Console.WriteLine(ActivityApi.MargulesGibbsExcess(1.0, 1.0, 0.5).ToString())

        Dim measured As UncertainResult = ActivityApi.MargulesGibbsExcess(
            New Measured(1.0, 0.01), New Measured(1.0, 0.01), New Measured(0.5, 0.01))
        Console.WriteLine("value=" & measured.Value.ToString() & " available=" & measured.IsAvailable.ToString())

        Try
            ActivityApi.MargulesGibbsExcess(1.0, 1.0, -0.1)
        Catch failure As ActivityException
            Console.WriteLine(failure.Kind.ToString() & " field=" & failure.Field)
        End Try
    End Sub
End Module
