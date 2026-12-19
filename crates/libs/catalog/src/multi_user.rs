use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub type ResourceId = Uuid;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaintenanceEventType {
    Cleaning,
    Lubrication,
    Repair,
    Modification,
    Inspection,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WishlistStatus {
    Wanted,
    OnOrder,
    Purchased,
    Ignored,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WishlistPriority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub struct DccAddress(u16);

impl DccAddress {
    pub fn new(value: u16) -> Option<Self> {
        (1..=10_239).contains(&value).then_some(Self(value))
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub created_at: DateTime<Utc>,
    pub last_modified_at: DateTime<Utc>,
    pub version: i32,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Money {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceCard {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub collection_item_id: Option<ResourceId>,
    pub owned_rolling_stock_id: Option<ResourceId>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceEvent {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub maintenance_card_id: ResourceId,
    pub event_type: MaintenanceEventType,
    pub performed_date: NaiveDate,
    pub performed_by: Option<String>,
    #[serde(alias = "description")]
    pub description: Option<String>,
    pub cost: Option<Money>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedRollingStock {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub collection_item_id: ResourceId,
    pub rolling_stock_id: Option<ResourceId>,
    pub notes: Option<String>,
    pub dcc_address: Option<DccAddress>,
    #[serde(alias = "installedDecoderManufacturerId")]
    pub installed_decoder_id: Option<String>,
    #[serde(alias = "currentCouplerManufacturerId")]
    pub current_coupler_id: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackProduct {
    pub manufacturer_id: String,
    pub product_code: String,
    pub name: Value,
    pub description: Option<Value>,
    pub details: Option<Value>,
    pub image: Option<String>,
    pub track_type: Option<String>,
    pub length: Option<Decimal>,
    pub radius: Option<Decimal>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInventory {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub name: String,
    pub description: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInventoryItem {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub track_inventory_id: ResourceId,
    pub manufacturer_id: Option<String>,
    pub product_code: Option<String>,
    pub quantity: i32,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackPurchase {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub track_inventory_id: ResourceId,
    pub purchase_date: NaiveDate,
    pub seller_id: Option<ResourceId>,
    pub price: Option<Money>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prototype {
    pub id: ResourceId,
    pub name: Value,
    pub description: Option<Value>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormationCategory {
    pub id: ResourceId,
    pub owner_id: Option<ResourceId>,
    pub name: String,
    pub is_public: bool,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainFormation {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub formation_category_id: Option<ResourceId>,
    pub name: String,
    pub description: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormationElement {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub train_formation_id: ResourceId,
    pub prototype_id: Option<ResourceId>,
    pub owned_rolling_stock_id: Option<ResourceId>,
    pub position_order: i32,
    pub traction_override: Option<i8>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wishlist {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub name: String,
    pub description: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WishlistItem {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub wishlist_id: ResourceId,
    pub railway_model_id: Option<String>,
    pub status: WishlistStatus,
    pub priority: WishlistPriority,
    pub notes: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Decoder {
    pub manufacturer_id: String,
    pub product_code: String,
    pub name: String,
    pub protocol: Option<String>,
    pub interface: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DigitalRollingStock {
    pub id: ResourceId,
    pub owner_id: ResourceId,
    pub owned_rolling_stock_id: Option<ResourceId>,
    pub decoder_manufacturer_id: Option<String>,
    pub decoder_product_code: Option<String>,
    pub dcc_address: Option<DccAddress>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CouplerType {
    pub manufacturer_id: String,
    pub slug: String,
    pub name: String,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seller {
    pub id: ResourceId,
    pub name: String,
    pub slug: String,
    pub email: Option<String>,
    pub website: Option<String>,
    pub is_active: bool,
    pub metadata: Metadata,
}

pub trait TrnResource {
    fn trn(&self) -> String;
}

macro_rules! uuid_trn {
    ($type:ty, $name:literal) => {
        impl TrnResource for $type {
            fn trn(&self) -> String {
                format!("trn:{}:{}", $name, self.id)
            }
        }
    };
}

uuid_trn!(MaintenanceCard, "maintenance-card");
uuid_trn!(MaintenanceEvent, "maintenance-event");
uuid_trn!(OwnedRollingStock, "owned-rolling-stock");
uuid_trn!(TrackInventory, "track-inventory");
uuid_trn!(TrackInventoryItem, "track-inventory-item");
uuid_trn!(TrackPurchase, "track-purchase");
uuid_trn!(Prototype, "prototype");
uuid_trn!(FormationCategory, "formation-category");
uuid_trn!(TrainFormation, "train-formation");
uuid_trn!(FormationElement, "formation-element");
uuid_trn!(Wishlist, "wishlist");
uuid_trn!(WishlistItem, "wishlist-item");
uuid_trn!(DigitalRollingStock, "digital-rolling-stock");
uuid_trn!(Seller, "seller");

impl TrnResource for TrackProduct {
    fn trn(&self) -> String {
        format!("trn:track:{}:{}", self.manufacturer_id, self.product_code)
    }
}

impl TrnResource for Decoder {
    fn trn(&self) -> String {
        format!("trn:decoder:{}:{}", self.manufacturer_id, self.product_code)
    }
}

impl TrnResource for CouplerType {
    fn trn(&self) -> String {
        format!("trn:coupler:{}:{}", self.manufacturer_id, self.slug)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dcc_address_enforces_protocol_range() {
        assert!(DccAddress::new(1).is_some());
        assert!(DccAddress::new(10_239).is_some());
        assert!(DccAddress::new(0).is_none());
        assert!(DccAddress::new(10_240).is_none());
    }

    #[test]
    fn wishlist_enums_use_api_values() {
        assert_eq!(serde_json::to_string(&WishlistStatus::OnOrder).unwrap(), "\"ON_ORDER\"");
        assert_eq!(serde_json::to_string(&WishlistPriority::High).unwrap(), "\"HIGH\"");
    }

    #[test]
    fn uuid_resources_have_trns() {
        let card = MaintenanceCard {
            id: Uuid::nil(),
            owner_id: Uuid::nil(),
            collection_item_id: None,
            owned_rolling_stock_id: Some(Uuid::nil()),
            metadata: Metadata {
                created_at: Utc::now(),
                last_modified_at: Utc::now(),
                version: 1,
            },
        };
        assert_eq!(card.trn(), "trn:maintenance-card:00000000-0000-0000-0000-000000000000");
    }
}
