# Integración numérica con CUDA

_Diciembre 1, 2026_

<hr/>

## Problema

Implementar con CUDA la integración numérica de una función de una variable real.

## Consideraciones

1. Se usan sumas de Riemann para aproximar la integral definida de una función $f: \mathbb{R} \rightarrow \mathbb{R}$:

    $$\int_{a}^{b} f(x)dx \approx \sum_{i=1}^{N} f(x_i)\Delta x,$$
    donde $x_i = a + i \cdot \Delta x$, $i = 0, 1, 2, ..., N$, y $\Delta x = \frac{b - a}{N}$ es constante.

2. $f(x) = e^{-x^2}$, $a = 0$ y $b = 1$.

3. Se reutiliza gran parte del código visto en clase (código para calcular con CUDA el producto punto de dos vectores).

## Análisis

El quid de la cuestión está en identificar el _resultado parcial_ que se obtiene de cada bloque de hilos y en el uso del especificador `__device__` en la función correcta.

## Solución

Un resultado parcial en el device es una suma parcial de productos,

$$\sum^{m < N}_{i}f(x_i)\Delta x,$$

para algún $m$.

La función a integrar se especifica con `__device__`; se invocará desde el kernel y se ejecutará en el device:

```C
__device__
double gaussian(double xi)
{
    return exp(-xi * xi);
}
```

```C
__global__
void kernelCuadratura(double a, double deltax, double *rDevice, int n)
{
    int i = threadIdx.x + blockDim.x * blockIdx.x;
    int I = threadIdx.x; /* índice local en el shared memory */
    int k;

    __shared__
    double partial_result[NT];
    partial_result[I] = 0.0;
    
    double xi;

    /* suma parcial de productos */
    if (i < n)
    {
        xi = a + i * deltax;
        partial_result[I] += gaussian(xi) * deltax;
    }

    __syncthreads();
    
    k = blockDim.x / 2;

    while (k > 0)
    {
        if (I < k)
        {
            partial_result[I] += partial_result[I + k];
        }

        __syncthreads();

        k /= 2;
    }

    if (I == 0)
    {
        rDevice[blockIdx.x] = partial_result[0];
    }
}
```

El resto de la implementación está en el archivo [cuadratura.cu](./cuadratura.cu).

Con $N = 10,000$,

$$
\int_{0}^{1} e^{-x^2}dx \approx 0.746856.
$$