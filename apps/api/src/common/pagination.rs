use serde::Deserialize;
use crate::error::AppError;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Clone, Deserialize)]
pub struct PageQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl PageQuery {
    pub fn normalized(&self) -> Result<(i64, i64), AppError> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(AppError::bad_request("invalid_limit", "limit must be between 1 and 100"));
        }
        if offset < 0 {
            return Err(AppError::bad_request("invalid_offset", "offset must be zero or greater"));
        }
        Ok((limit, offset))
    }
}

#[derive(Debug, serde::Serialize)]
pub struct PageMeta {
    pub limit: i64,
    pub offset: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_applied() {
        let query = PageQuery { limit: None, offset: None };
        assert_eq!(query.normalized().unwrap(), (50, 0));
    }

    #[test]
    fn limit_is_bounded() {
        for limit in [0, 101, -1] {
            let query = PageQuery { limit: Some(limit), offset: None };
            assert!(query.normalized().is_err());
        }
    }

    #[test]
    fn negative_offset_is_rejected() {
        let query = PageQuery { limit: None, offset: Some(-1) };
        assert!(query.normalized().is_err());
    }
}
