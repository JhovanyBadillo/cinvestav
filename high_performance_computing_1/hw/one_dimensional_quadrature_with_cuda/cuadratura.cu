#include <stdio.h>
#include <stdlib.h>
#include <math.h>

#define NT 64 /* cada bloque de hilos será de 64 hilos */
#define N 100 /* puntos en la partición */

__device__
double f(double xi)
{
    return xi * xi;
}

__device__
double gaussian(double xi)
{
    return exp(-xi * xi);
}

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

double cuadraturaEnDevice(double a, double b, int n)
{
    double deltax = (b - a) / n;

    /* resultados parciales en el device y en el host */
    double *rDevice, *rHost;

    int nb = (int)ceil((double)n/(double)NT); /* número de bloques */
    int size_partial_results = nb * sizeof(double);

    cudaMalloc(&rDevice, size_partial_results);

    kernelCuadratura<<<nb, NT>>>(a, deltax, rDevice, n);
    
    rHost = (double *)calloc(nb, sizeof(double));

    cudaMemcpy(rHost, rDevice, size_partial_results, cudaMemcpyDeviceToHost);

    double suma = 0.0;
    
    int i;
    
    for (i = 0; i < nb; i++)
    {
        suma += rHost[i];
    }

    free(rHost);
    cudaFree(rDevice);

    return suma;
}

int main(int argc, char **argv)
{
    int n;
    double suma;

    n = (argc > 1) ? atoi(argv[1]) : N;

    double a = 0.0, b = 1.0;

    suma = cuadraturaEnDevice(a, b, n);

    printf("suma = %lf\n", suma);
}