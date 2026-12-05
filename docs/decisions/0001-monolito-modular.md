# ADR 0001: Arquitectura de Monolito Modular

**Fecha:** 2026-12-04  
**Estado:** Aceptado  
**Contexto:** MK-002 (Architecture Specification)

## Contexto

ATLAS es un sistema veterinario integral diseñado para funcionar en computadoras individuales y redes locales (LAN). El sistema debe ser altamente eficiente en el uso de recursos (RAM, CPU) para poder correr en hardware modesto, pero al mismo tiempo debe ser mantenible, seguro y capaz de crecer. 

Existe la tentación de usar microservicios (dividir todo en pequeños servicios independientes). Sin embargo, para un solo equipo de desarrollo y un despliegue local/pequeño, los microservicios añaden una complejidad innecesaria (redes, contenedores, latencia, manejo de fallos distribuidos).

## Decisión

Se implementará una arquitectura de **monolito modular** utilizando Rust.

1. **Un solo binario ejecutable:** Backend HTTP (Axum) y acceso a base de datos (SQLx/SQLite) viven en el mismo proceso.
2. **Módulos estrictos:** El código se divide por dominio (`clients`, `patients`, `clinical`, `inventory`, `finance`). Cada módulo tiene límites claros y se comunica a través de interfaces bien definidas.
3. **Base de datos centralizada:** SQLite es administrado exclusivamente por este único proceso (usando WAL para concurrencia).
4. **Sin dependencias externas obligatorias:** El sistema funciona offline. Integraciones (Telegram, IA) son opcionales y desacopladas.

## Consecuencias

**Positivas:**
- **Despliegue trivial:** Un solo archivo `.exe` y un archivo `.db`. Sin Docker, sin Kubernetes.
- **Máxima eficiencia:** Cero latencia de red interna. Rust garantiza bajo consumo de memoria.
- **Refactorización segura:** Si un módulo crece demasiado, se puede extraer a un servicio aparte en el futuro sin reescribir todo.
- **Seguridad:** Un solo perímetro de red. SQLite no está expuesto a la LAN directamente.

**Negativas / Riesgos:**
- **Acoplamiento accidental:** Si no se es disciplinado, los módulos pueden terminar dependiendo unos de otros de forma desordenada (código espagueti).
- **Escalabilidad vertical:** El sistema dependerá de la potencia de la máquina servidor. Escalar a miles de clínicas requeriría una reescritura hacia microservicios (pero ese no es el objetivo actual).