# Trenako Multi-User Manifest Schema Migration Plan

## 📌 Quick Start

This directory contains a comprehensive migration plan to transform Trenako from a single-user catalog application into a multi-user platform aligned with the Rusty Shed Import Manifest JSON schema.

**👉 [START HERE: Index of All Documents](00-INDEX.md)**

---

## 🎯 What's Inside

### For Quick Review (15 minutes)
1. [Executive Summary](01-executive-summary.md) - High-level overview
2. [Project Decisions](15-project-decisions.md) - All 8 key decisions resolved ✅

### For Architecture Review (1-2 hours)
1. [Repository Architecture](02-repository-architecture.md) - Current state assessment
2. [Multi-User Ownership](04-multi-user-ownership.md) - Ownership classification matrix
3. [Database Schema](07-database-schema.md) - Complete schema design

### For Implementation Planning (2-3 hours)
1. [Implementation Phases](13-implementation-phases.md) - 8 phases, 25-30 days
2. [REST API Endpoints](08-rest-api-endpoints.md) - 60+ endpoints
3. [Testing Strategy](12-testing-strategy.md) - Comprehensive test plan

### For Deep Dive (4+ hours)
- All 16 documents covering every aspect of the migration

---

## 📂 Document Organization

```
docs/migration/
├── 00-INDEX.md                                (Navigation hub)
├── 01-executive-summary.md                   (Overview)
├── 02-repository-architecture.md             (Current state)
├── 03-openapi-specification.md               (API contract)
├── 04-multi-user-ownership.md                (Ownership model)
├── 05-entity-mapping.md                      (25+ entities)
├── 06-identifiers-and-trn.md                 (ID strategy)
├── 07-database-schema.md                     (Schema design)
├── 08-rest-api-endpoints.md                  (60+ endpoints)
├── 09-rust-implementation.md                 (Code patterns)
├── 10-authentication-authorization.md        (Auth design)
├── 11-validation-referential-integrity.md   (Constraints)
├── 12-testing-strategy.md                    (Test plan)
├── 13-implementation-phases.md               (Timeline)
├── 14-risks-and-decisions.md                 (Risks)
├── 15-project-decisions.md                   (Decisions log)
├── 16-implementation-checklist.md            (Checklist)
└── README.md                                  (This file)
```

---

## ✨ Key Highlights

### New Architecture
- ✅ **Multi-user support** with ownership enforcement
- ✅ **10 shared catalog entities** (Manufacturer, Railway, Prototype, etc.)
- ✅ **10 user-owned entities** (Collection, Wishlist, TrainFormation, etc.)
- ✅ **Role-based access** (Admin + User roles)

### New Features (Phase 7)
- 🆕 **RailwayModelProposal workflow**: Users propose, admins approve
- 🆕 **Admin functionality**: Create/edit catalog models
- 🆕 **Seller favoriting**: Global sellers with personal favorites
- 🆕 **Soft deletes**: Protect referenced catalog data

### Database Changes
- **14 new tables** for multi-user features
- **Rename**: 2 tables to align with target schema
- **Soft deletes**: Catalog entities get `deleted_at` timestamp
- **Ownership enforcement**: User ID in queries and foreign keys

### API Changes
- **60+ REST endpoints** across 25+ entities
- **TRN identifiers**: Consistent resource naming (e.g., `trn:manufacturer:{slug}`)
- **OpenAPI alignment**: Proper security definitions and schemas
- **Standard pagination/filtering** on collection endpoints

---

## 🔄 Implementation Timeline

| Phase | Scope | Duration | Key Tasks |
|-------|-------|----------|-----------|
| 1 | OpenAPI Alignment | 1-2 days | Define target API contract |
| 2 | Multi-User Architecture | 1-2 days | User entity, JWT auth, AuthContext |
| 3 | Database Schema | 3-5 days | Modify migrations, add tables |
| 4 | Domain Models | 3-5 days | Rename/create Rust types |
| 5 | REST API Implementation | 5-7 days | Implement 60+ endpoints |
| 6 | Advanced Features | 3-4 days | Relationships, nested resources |
| **7** | **Admin + Proposals + Soft Deletes** | **2-3 days** | **NEW: Proposal workflow, favoriting** |
| 8 | Testing & Verification | 2-3 days | Full test suite validation |
| **Total** | **Full Migration** | **25-30 days** | **Production ready** |

---

## 🎓 Project Decisions (All Resolved ✅)

| # | Decision | Outcome |
|---|----------|---------|
| 1 | Seller Ownership | **SHARED** (global) + user favoriting |
| 2 | Prototype Visibility | **ALWAYS PUBLIC** (master data) |
| 3 | FormationCategory | **User-created** + is_public flag |
| 4 | Admin Features | **NEW** RailwayModelProposal workflow |
| 5 | Data Migration | **NOT REQUIRED** (clean slate) |
| 6 | Import/Export | **OUT OF SCOPE** (future work) |
| 7 | Delete Strategy | **Soft delete** for catalog, hard delete for user data |
| 8 | Authentication | **JWT** (1-hr access, 7-day refresh) |

---

## 🎯 Entity Ownership Summary

```
SHARED CATALOG (10 entities - global, immutable):
  Manufacturer, RailwayCompany, Scale, RailwayModel, 
  RollingStock, Decoder, TrackProduct, CouplerType, 
  Prototype, Seller

USER-OWNED (10 entities - private, owned by user):
  Collection, CollectionItem, OwnedRollingStock, MaintenanceCard,
  TrackInventory, Wishlist, DigitalRollingStock, MaintenanceEvent*,
  TrackInventoryItem*, WishlistItem*
  (* = nested under parent)

MIXED OWNERSHIP (2 entities):
  FormationCategory (user-created, is_public flag for sharing)
  TrainFormation (references FormationCategory)
```

---

## 🔐 Key Architectural Decisions

### 1. Ownership Enforcement
- Repository methods include `user_id` parameter
- SQL queries: `WHERE owner_id = $user_id`
- Composite foreign keys for nested entities
- Database constraints prevent cross-user access

### 2. Soft Delete Protection
- Catalog entities: `deleted_at TIMESTAMP NULL`
- Prevents cascading deletes of referenced data
- Query pattern: `WHERE deleted_at IS NULL`
- Maintains referential integrity

### 3. TRN Identifiers
- Consistent naming: `trn:entity-type:{unique-part}`
- 24 distinct patterns across all entities
- Exposed in API (not database primary keys)
- UUID for internal keys where appropriate

### 4. Admin Workflow
- Admins create/edit RailwayModels (catalog)
- Users propose new models via RailwayModelProposal
- Admins approve (creates model) or reject (with feedback)
- Community-driven catalog improvements

### 5. Seller Favoriting
- Sellers are shared/global (no owner_id)
- Users can favorite sellers for quick access
- New `user_favorite_sellers` join table
- Independent of user's own data

---

## ✅ Ready for Implementation

The plan is **complete, actionable, and ready for Phase 1 (OpenAPI Alignment)**.

### What's Included:
- ✅ Complete entity mapping (25+ entities)
- ✅ Detailed database schema design
- ✅ 60+ REST API endpoint definitions
- ✅ Full testing strategy
- ✅ Implementation checklist per phase
- ✅ Risk assessment and mitigation
- ✅ All 8 project decisions resolved

### What's NOT Included (Out of Scope):
- ❌ Import/Export functionality
- ❌ Data migration from single-user version
- ❌ Implementation code
- ❌ Database migrations (documented, not implemented)

---

## 👥 Review Guidance

### For Project Managers
→ Read: [Executive Summary](01-executive-summary.md) + [Implementation Phases](13-implementation-phases.md) + [Project Decisions](15-project-decisions.md)
- **Time**: 20 minutes

### For Architects
→ Read: [Repository Architecture](02-repository-architecture.md) → [Multi-User Ownership](04-multi-user-ownership.md) → [Database Schema](07-database-schema.md) → [REST API Endpoints](08-rest-api-endpoints.md)
- **Time**: 1-2 hours

### For Backend Engineers
→ Read: [All technical documents](00-INDEX.md)
- Review implementation patterns in [09-rust-implementation.md](09-rust-implementation.md)
- Study database schema in [07-database-schema.md](07-database-schema.md)
- Plan Phase 1 work from [03-openapi-specification.md](03-openapi-specification.md)
- **Time**: 3-4 hours

### For QA/Testing Teams
→ Read: [Testing Strategy](12-testing-strategy.md) + [Implementation Checklist](16-implementation-checklist.md)
- **Time**: 1 hour

---

## 📞 Questions & Clarifications

All 8 previously unresolved questions have been clarified and documented in [15-project-decisions.md](15-project-decisions.md).

If new questions arise during implementation, refer to:
1. [Project Decisions](15-project-decisions.md) - For architectural decisions
2. [Entity Mapping](05-entity-mapping.md) - For entity relationships
3. [Database Schema](07-database-schema.md) - For data structure questions

---

## 📊 Statistics

| Metric | Count |
|--------|-------|
| Total Entities | 27 |
| Shared Catalog Entities | 10 |
| User-Owned Entities | 10 |
| Mixed Entities | 2 |
| New Relationship Tables | 2 |
| REST API Endpoints | 60+ |
| TRN Identifier Patterns | 24 |
| Implementation Phases | 8 |
| Estimated Duration | 25-30 days |
| Documents | 16 |
| Total Lines (Original) | 3,177 |
| Average per Document | ~200 |

---

## 🚀 Next Steps

1. **Review Phase** (Day 1-2)
   - Architecture review
   - Decisions validation
   - Risk assessment

2. **Phase 1 Kickoff** (Day 3)
   - Start OpenAPI alignment
   - Define target API contract
   - Create endpoint stubs

3. **Phase 2-8 Execution** (Day 4-30)
   - Follow implementation phases
   - Build incrementally
   - Verify at each stage

---

**Last Updated**: 2024-12-12  
**Status**: READY FOR IMPLEMENTATION  
**Branch**: `migration/multi-user-manifest-schema`  
**PR**: [#26](https://github.com/CarloMicieli/trenako/pull/26)

[👉 Start with the Index](00-INDEX.md)
