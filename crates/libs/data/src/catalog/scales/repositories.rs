use crate::catalog::scales::scale_row::ScaleRow;
use anyhow::Context;
use async_trait::async_trait;
use catalog::common::TrackGauge;
use catalog::scales::commands::new_scales::NewScaleCommand;
use catalog::scales::commands::repositories::NewScaleRepository;
use catalog::scales::queries::find_all_scales::FindAllScalesRepository;
use catalog::scales::queries::find_scale_by_id::FindScaleByIdRepository;
use catalog::scales::scale::Scale;
use catalog::scales::scale_id::ScaleId;
use catalog::scales::standard::Standard;
use common::queries::converters::ToOutputConverter;
use common::queries::errors::DatabaseError;
use common::unit_of_work::postgres::PgUnitOfWork;

#[derive(Debug)]
pub struct ScalesRepository;

#[async_trait]
impl<'db> NewScaleRepository<'db, PgUnitOfWork<'db>> for ScalesRepository {
    async fn exists(&self, scale_id: &ScaleId, unit_of_work: &mut PgUnitOfWork) -> Result<bool, anyhow::Error> {
        let result = sqlx::query!(
            "SELECT scale_id FROM scales WHERE scale_id = $1 AND deleted_at IS NULL LIMIT 1",
            scale_id
        )
        .fetch_optional(&mut *unit_of_work.transaction)
        .await
        .context("A database failure was encountered while trying to check for scale existence.")?;

        Ok(result.is_some())
    }

    async fn insert(&self, new_scale: &NewScaleCommand, unit_of_work: &mut PgUnitOfWork) -> Result<(), anyhow::Error> {
        let scale_id = &new_scale.scale_id;
        let request = &new_scale.payload;
        let metadata = &new_scale.metadata;

        sqlx::query!(
            r#"INSERT INTO scales (
                    scale_id,
                    name,
                    ratio,
                    gauge_millimeters,
                    gauge_inches,
                    track_gauge,
                    description_de, 
                    description_en,
                    description_fr, 
                    description_it,
                    standards,
                    created_at,
                    version
                )
                VALUES (
                    $1, $2, $3, $4, $5, $6,
                    $7, $8, $9, $10, 
                    $11, $12, $13
                )"#,
            scale_id as &ScaleId,
            request.name,
            request.ratio,
            request.gauge_millimeters,
            request.gauge_inches,
            request.track_gauge as TrackGauge,
            request.description.german(),
            request.description.english(),
            request.description.french(),
            request.description.italian(),
            &request.standards as &Vec<Standard>,
            metadata.created(),
            metadata.version() as i32
        )
        .execute(&mut *unit_of_work.transaction)
        .await
        .context("A database failure was encountered while trying to store a scale.")?;

        Ok(())
    }
}

#[async_trait]
impl<'db> FindAllScalesRepository<'db, PgUnitOfWork<'db>> for ScalesRepository {
    async fn find_all(&self, unit_of_work: &mut PgUnitOfWork) -> Result<Vec<Scale>, DatabaseError> {
        let results = sqlx::query_as!(
            ScaleRow,
            r#"SELECT
                scale_id as "scale_id: ScaleId",
                name,
                ratio,
                gauge_millimeters,
                gauge_inches,
                track_gauge as "track_gauge: TrackGauge",
                description_de, 
                description_en,
                description_fr, 
                description_it,
                standards as "standards!: Vec<Standard>",
                created_at,
                last_modified_at,
                version
            FROM scales
            WHERE deleted_at IS NULL
            ORDER BY name"#
        )
        .fetch_all(&mut *unit_of_work.transaction)
        .await
        .context("A database failure was encountered while trying to fetch scales.")?;

        results.to_output().map_err(DatabaseError::ConversionError)
    }
}

#[async_trait]
impl<'db> FindScaleByIdRepository<'db, PgUnitOfWork<'db>> for ScalesRepository {
    async fn find_by_id(
        &self,
        scale_id: &ScaleId,
        unit_of_work: &mut PgUnitOfWork<'db>,
    ) -> Result<Option<Scale>, DatabaseError> {
        let result = sqlx::query_as!(
            ScaleRow,
            r#"SELECT
                scale_id as "scale_id: ScaleId",
                name,
                ratio,
                gauge_millimeters,
                gauge_inches,
                track_gauge as "track_gauge: TrackGauge",
                description_de, 
                description_en,
                description_fr, 
                description_it,
                standards as "standards!: Vec<Standard>",
                created_at,
                last_modified_at,
                version
            FROM scales
            WHERE scale_id = $1 AND deleted_at IS NULL"#,
            scale_id
        )
        .fetch_optional(&mut *unit_of_work.transaction)
        .await
        .context("A database failure was encountered while trying to fetch a scale.")?;

        result.to_output().map_err(DatabaseError::ConversionError)
    }
}
