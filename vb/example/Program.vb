Imports System
Imports System.Globalization
Imports RiceMath.FluidNetwork

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        ' flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130
        Dim loss As Pair = FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
        Console.WriteLine("loss " & loss.First.ToString("F6", inv) & " m, slope " & loss.Second.ToString("F6", inv))

        ' flow, diameter and viscosity, each with a standard deviation
        Dim re As Uncertain = FluidNetwork.Reynolds(New Measured(0.01, 0.0001), New Measured(0.1, 0.001), New Measured(0.000001, 0.00000001))
        Console.WriteLine("reynolds " & re.Value.ToString("F3", inv) & " +/- " & re.StdDev.ToString("F3", inv))

        Try
            FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, -1.0, 130.0)
        Catch ex As FluidNetworkException
            Console.WriteLine("rejected: " & ex.Kind.ToString() & " in " & ex.Field)
        End Try
    End Sub
End Module
