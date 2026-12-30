SubProceso IncrementarArreglo(valores)
    valores[1] <- valores[1] + 1
FinSubProceso

SubProceso Cambiar(valor Por Valor, copia Por Copia, referencia Por Referencia)
    valor <- valor + 1
    copia <- copia + 2
    referencia <- referencia + 3
FinSubProceso

Algoritmo Pasajes
    Dimension valores[1]
    valores[1] <- 1
    original <- 4
    copia <- 4
    referencia <- 4
    IncrementarArreglo(valores)
    Cambiar(original, copia, referencia)
    Escribir valores[1], ":", original, ":", copia, ":", referencia
FinAlgoritmo
