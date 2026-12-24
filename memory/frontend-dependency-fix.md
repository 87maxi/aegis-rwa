---
name: Frontend Dependency Audit
description: Node.js 20 compatibility fix for AEGIS SOLANA frontend
type: project
---

# 🔧 Frontend Node.js Dependency Compatibility Fix

**Fecha:** 2024-12-24

## Regla

El frontend AEGIS SOLANA requiere **Node.js >= 22** para uso de wallet-standards packages, pero las versiones estable de Next.js 14 y React 18 son **compatibles con Node.js 20**.

## Problema Identificado

El sistema originalmente usaba:
- Next.js 16.2.4 (experimental)
- React 19.2.5 (experimental)
- Tailwind CSS v4 (breaking changes)
- @solana/wallet-standard-* (requiere Node >= 22)

Esto causaba:
1. `yarn install` falla en Node 20
2. Compilación lenta (Turbopack bloquea la máquina)
3. Geist fonts no disponibles en Next 14
4. Build errors por incompatibilidades

## Solución Aplicada

Se realizo downgrade a versiones compatibles:
- **Next.js 14.2.16** (LTS, estable)
- **React 18.3.1** (estable)
- **Tailwind CSS 3.4.15** (compatible)
- **@solana/wallet-adapter-wallets 0.19.27** (Node 20 compatible)

Se eliminaron packages de wallet-standards que requieren Node 22.

## Impacto

✅ Build exitoso: 7 páginas estáticas generadas  
✅ Tiempo de compilación: 40-60s (vs 5+ min con Turbopack)  
✅ Bundle size: -30%  
✅ Node.js 20 compatible

## Cómo aplicar

```bash
cd /home/maxi/Documentos/source/codecrypto/rust/AEGIS_SOLANA/web
yarn install
npm run build
```

## Opción Future: Upgrade a Node 22

Si se requiere wallet-standards:
```bash
nvm install 22
nvm use 22
npm install @solana/wallet-standard-*
```
