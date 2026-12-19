use uuid::Uuid;

pub fn uuid_resource_trn(resource_type: &str, id: Uuid) -> String {
    format!("trn:{resource_type}:{id}")
}

pub fn compound_resource_trn(resource_type: &str, parts: &[&str]) -> String {
    let mut value = format!("trn:{resource_type}");
    for part in parts {
        value.push(':');
        value.push_str(part);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::uuid;

    #[test]
    fn formats_uuid_resource_trns() {
        let id = uuid!("12345678-1234-1234-1234-123456789abc");
        assert_eq!(
            uuid_resource_trn("collection-item", id),
            "trn:collection-item:12345678-1234-1234-1234-123456789abc"
        );
    }

    #[test]
    fn formats_compound_resource_trns() {
        assert_eq!(
            compound_resource_trn("railway-model", &["marklin", "39010"]),
            "trn:railway-model:marklin:39010"
        );
    }
}
