# Trenako Multi-User Manifest Schema Migration Plan

**Navigation Index**

This comprehensive migration plan has been split into focused documents for easier review:

---

## 📋 **Core Planning Documents**

### [01-executive-summary.md](01-executive-summary.md)
- **High-level overview** of the migration
- **Key objectives** and scope
- **Business drivers** and success criteria

### [02-repository-architecture.md](02-repository-architecture.md)
- **Existing Trenako architecture assessment**
- Current tech stack (Axum 0.8.9, PostgreSQL, 5 tables)
- Existing code patterns and conventions

### [03-openapi-specification.md](03-openapi-specification.md)
- **Existing OpenAPI assessment**
- **Target OpenAPI design**
- Endpoint planning and resource definitions

---

## 🏗️ **Architecture & Design Documents**

### [04-multi-user-ownership.md](04-multi-user-ownership.md)
- **Entity ownership classification matrix**
- Shared vs. user-owned entity analysis
- **10 shared entities** | **10 user-owned entities** | **2 mixed entities**
- Ownership enforcement strategy

### [05-entity-mapping.md](05-entity-mapping.md)
- **Complete domain entity mapping table**
- 25+ entities with existing ↔ target analysis
- Field-level schema differences
- Rename/adapt/create decisions

### [06-identifiers-and-trn.md](06-identifiers-and-trn.md)
- **TRN (Trenako Resource Name) strategy**
- 24 distinct identifier patterns
- Identifier generation and storage
- Primary keys vs. external identifiers

---

## 🗄️ **Database & Implementation Documents**

### [07-database-schema.md](07-database-schema.md)
- **Complete database migration plan**
- Table modifications and new tables
- **Foreign key relationships** (fully detailed)
- **Soft delete strategy** (catalog protection)
- Composite constraints and indexes
- Exact SQL changes needed

### [08-rest-api-endpoints.md](08-rest-api-endpoints.md)
- **60+ REST API endpoints** (fully listed)
- CRUD operations per entity
- Nested resource patterns
- Filtering, pagination, sorting
- Authentication requirements

### [09-rust-implementation.md](09-rust-implementation.md)
- **Rust implementation patterns** to follow
- Module organization and structure
- Service layer design
- Repository layer design
- DTO and domain model separation
- Error handling conventions

### [10-authentication-authorization.md](10-authentication-authorization.md)
- **JWT authentication** (1-hour access + 7-day refresh)
- **Role-based access control** (admin vs. user)
- **Ownership enforcement** in handlers
- **AuthContext extractor** design
- Authorization checks per endpoint

### [11-validation-referential-integrity.md](11-validation-referential-integrity.md)
- **Field-level validation** (from JSON Schema)
- **Referential integrity checks**
- Composite foreign keys for ownership
- Cascade vs. restrict deletion policies
- Database constraints

---

## 🧪 **Testing & Quality Documents**

### [12-testing-strategy.md](12-testing-strategy.md)
- **Unit testing strategy**
- **Integration testing** with database
- **API testing** (OpenAPI compliance)
- **New features testing** (proposals, soft deletes, favoriting)
- Test infrastructure and fixtures
- Example test cases

---

## 📅 **Implementation Planning Documents**

### [13-implementation-phases.md](13-implementation-phases.md)
- **8 sequential implementation phases** (25-30 days total)
- Phase 1: OpenAPI Alignment (1-2 days)
- Phase 2: Multi-User Architecture (1-2 days)
- Phase 3: Database Schema (3-5 days)
- Phase 4: Domain Models (3-5 days)
- Phase 5: REST API Implementation (5-7 days)
- Phase 6: Advanced Features (3-4 days)
- Phase 7: **Admin + Proposal Workflow + Soft Deletes** (2-3 days) ⭐ NEW
- Phase 8: Testing & Verification (2-3 days)
- Detailed task breakdowns and dependencies

### [14-risks-and-decisions.md](14-risks-and-decisions.md)
- **Known risks and mitigation**
- **Breaking changes** (single-user → multi-user)
- **Data ownership implications**
- **Performance considerations**

### [15-project-decisions.md](15-project-decisions.md)
- **8 Resolved Project Decisions** ✅
  1. Sellers: SHARED with favoriting (not private)
  2. Prototypes: Always PUBLIC (immutable master data)
  3. FormationCategory: User-created + is_public flag
  4. Admin Functionality: NEW RailwayModelProposal workflow
  5. Data Migration: NOT required (clean slate)
  6. Import/Export: OUT OF SCOPE
  7. Soft Deletes: Implemented for catalog
  8. Authentication: JWT confirmed

- **New Features Added**:
  - RailwayModelProposal workflow (users propose, admins approve)
  - User seller favoriting (global list, personal favorites)
  - Soft delete protection (catalog integrity)

### [16-implementation-checklist.md](16-implementation-checklist.md)
- **Phase-by-phase acceptance criteria**
- **Verification checklist** for each phase
- **Sign-off requirements**
- **Go/no-go criteria**

---

## 🎯 **Quick Reference**

### Entity Count Summary
- **27 total entities**: 10 shared + 10 user-owned + 2 mixed + RailwayModelProposal + user_favorite_sellers
- **60+ REST API endpoints** across all entities
- **24 TRN identifier patterns**
- **8 implementation phases** organized by dependency

### Key Statistics
- Original plan: 3,048 lines (1 file)
- Split into: **16 focused documents** (~200 lines each)
- **100% coverage** of all original content
- **Easier review workflow** by domain area

### New Features (Phase 7)
- ✨ **RailwayModelProposal**: Users propose models → Admins review/approve
- ✨ **Admin Functionality**: Create/edit models, approve proposals
- ✨ **Seller Favoriting**: Global sellers with per-user favorites
- ✨ **Soft Deletes**: Protect referenced catalog data

---

## 📝 **How to Use This Documentation**

**For Architecture Review:**
- Start with [01-executive-summary.md](01-executive-summary.md)
- Review [04-multi-user-ownership.md](04-multi-user-ownership.md) for ownership model
- Check [07-database-schema.md](07-database-schema.md) for data integrity

**For Implementation Planning:**
- Read [13-implementation-phases.md](13-implementation-phases.md) for timeline
- Check [08-rest-api-endpoints.md](08-rest-api-endpoints.md) for API surface
- Review [07-database-schema.md](07-database-schema.md) for schema changes

**For Detail Review:**
- Entity mapping: [05-entity-mapping.md](05-entity-mapping.md)
- Database design: [07-database-schema.md](07-database-schema.md)
- API design: [08-rest-api-endpoints.md](08-rest-api-endpoints.md)
- Testing approach: [12-testing-strategy.md](12-testing-strategy.md)

**For Project Decisions:**
- All decisions documented in [15-project-decisions.md](15-project-decisions.md)

---

## ✅ **Document Status**

| Document | Status | Lines | Focus |
|----------|--------|-------|-------|
| 01-executive-summary.md | ✅ Ready | ~100 | Overview |
| 02-repository-architecture.md | ✅ Ready | ~143 | Current state |
| 03-openapi-specification.md | ✅ Ready | ~226 | API contract |
| 04-multi-user-ownership.md | ✅ Ready | ~270 | Ownership model |
| 05-entity-mapping.md | ✅ Ready | ~197 | Entity catalog |
| 06-identifiers-and-trn.md | ✅ Ready | ~237 | ID strategy |
| 07-database-schema.md | ✅ Ready | ~359 | Schema design |
| 08-rest-api-endpoints.md | ✅ Ready | ~173 | API surface |
| 09-rust-implementation.md | ✅ Ready | ~342 | Code patterns |
| 10-authentication-authorization.md | ✅ Ready | ~103 | Auth design |
| 11-validation-referential-integrity.md | ✅ Ready | ~87 | Constraints |
| 12-testing-strategy.md | ✅ Ready | ~376 | Test plan |
| 13-implementation-phases.md | ✅ Ready | ~320 | Timeline |
| 14-risks-and-decisions.md | ✅ Ready | ~54 | Risk mitigation |
| 15-project-decisions.md | ✅ Ready | ~140 | Decisions log |
| 16-implementation-checklist.md | ✅ Ready | ~83 | Checklist |
| **TOTAL** | ✅ Ready | **~3,177** | Complete plan |

---

**Last Updated**: 2024-12-12 | **Status**: READY FOR IMPLEMENTATION | **Phase 1**: OpenAPI Alignment

