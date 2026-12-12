[Back to Index](00-INDEX.md) | [Next Document →](#)

# Executive Summary

---


This document describes the comprehensive migration plan for Trenako to support the Rusty Shed Import Manifest schema (`manifest_schema.json v1.0`), transforming it from a single-user application to a multi-user, multi-tenant system while aligning its domain model, database schema, REST API, and OpenAPI specification with the target schema.

### Key Findings

- **Current State**: Trenako is a single-user application focused on catalog management (manufacturers, railways, scales, catalog items, rolling stocks)
- **Target State**: Multi-user application supporting complete railway model collection management with collections, wishlists, maintenance tracking, track inventory, train formations, and digital decoder management
- **Scope**: 20+ new entities, 15+ modified entities, 7+ database migration modifications, complete OpenAPI redesign, multi-user ownership and isolation throughout

### Critical Architectural Changes

1. **User System**: Introduce users, authentication, and authorization (Phase 2)
2. **Ownership Model**: All user-generated content becomes user-owned; catalog data remains shared
3. **TRN Identifiers**: Adopt TRN (Traceable Resource Number) naming convention across all APIs
4. **Database Evolution**: Extend existing tables with user ownership; create new user-owned entity tables
5. **API Restructuring**: Transition from single-user to multi-user REST endpoints with ownership enforcement

---


---

[Back to Index](00-INDEX.md)
