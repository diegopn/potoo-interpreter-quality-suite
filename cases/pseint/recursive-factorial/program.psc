Funcion resultado <- Factorial(numero)
    Si numero <= 1 Entonces
        resultado <- 1
    Sino
        resultado <- numero * Factorial(numero - 1)
    Fin Si
Fin Funcion

Algoritmo Recursion
    Escribir Factorial(5)
FinAlgoritmo
