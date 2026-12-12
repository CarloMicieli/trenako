[Back to Index](00-INDEX.md) | [Next Document →](#)

# Project Decisions & Resolutions

---


### Breaking Changes

1. **API Path Changes**: Existing `/manufacturers` → `/api/v1/manufacturers`
   - All clients must update API endpoints
   - Consider maintaining `/api/v1-legacy/` routes temporarily for backward compatibility

2. **Authentication Requirement**: New user-owned resources require JWT token
   - Existing clients with no auth support will break
   - Public endpoints (catalog) remain unauthenticated

3. **ID Format Changes**: CatalogItem → RailwayModel ID format changes
   - `marklin_39010_h0` → `marklin_39010` (scale removed from ID)
   - Database migration must handle existing data

4. **Table Renames**: railways → railway_companies, catalog_items → railway_models
   - Any existing integrations referencing old table names will break
   - Database views could provide compatibility layer

5. **Enum Value Changes**: E.g., `NOT_AVAILABLE` → `NOT_APPLICABLE`
   - Existing stored values must be migrated/validated
   - Deserialization should handle both old and new values

### Technical Risks

1. **Database Migration Complexity**: Renaming tables and restructuring composite keys is risky
   - **Mitigation**: Comprehensive test database with large dataset, rollback plan, staging environment validation

2. **Data Loss Risk**: Scale moved from catalog_items to rolling_stocks
   - **Mitigation**: Ensure all existing catalog_items have rolling_stock entries, preserve historical data

3. **Performance Impact**: Adding owner_id to all queries and indexes
   - **Mitigation**: Create strategic indexes, test with realistic dataset sizes

4. **JWT Token Expiration**: Existing sessions will not work
   - **Mitigation**: Clear communication about re-login requirement, mobile app support for token refresh

5. **Foreign Key Constraint Violations**: Cross-user references during import
   - **Mitigation**: Comprehensive referential integrity validation before import, transaction rollback on failure

### Operational Risks

1. **Downtime during Migration**: Large database schema changes may require downtime
   - **Mitigation**: Plan for maintenance window, have rollback procedure, test on staging

2. **Data Integrity**: Ensuring no data loss or corruption during migration
   - **Mitigation**: Backups before migration, verification queries after migration

3. **User Communication**: Users need to know about breaking changes
   - **Mitigation**: Documentation, deprecation warnings, migration guide

---


---

[Back to Index](00-INDEX.md)
