//! 产品库：型号 → BLE 广播 UUID / 服务 UUID / 读写特征 UUID。
//!
//! 数据来源：EDIFIER Connect 8.5.3 的 `assets/products_release.json`。该文件是
//! Base64(AES-256-CBC/PKCS5) 密文，解密参数硬编码在 App 内（`CryptUtil.java:11,21`）。
//! 解密后共 345 条记录、69 个字段；本仓库内置的是解密后的 JSON
//! （`data/products.8.5.3.json`），因此**离线可用，不依赖 Edifier 服务端**。
//!
//! 连接流程依据 `BLEManager.java:337-419`：按服务 UUID 找服务，再用读/写特征 UUID
//! 取出两个特征；读特征要开 notification 并写 CCCD。

use serde::Deserialize;

/// 内置产品库 JSON。
const PRODUCTS_JSON: &str = include_str!("../../data/products.8.5.3.json");

/// Edifier 的蓝牙公司 ID（`BLEManager.java:40`）。
pub const EDIFIER_MANUFACTURER_ID: u16 = 2016;

/// 产品库中的一条型号记录。只保留本工程要用的字段；未列出的字段被忽略。
#[derive(Debug, Clone, Deserialize)]
pub struct Product {
    #[serde(rename = "ProductName", default)]
    pub name: String,
    #[serde(rename = "ProductModel", default)]
    pub model: String,
    /// 广播里的 16-bit 服务 UUID（扫描过滤用）。
    #[serde(rename = "ProductSearchUuid", default)]
    pub search_uuid: Option<String>,
    /// 控制服务 UUID。
    #[serde(rename = "ProductServiceUuid", default)]
    pub service_uuid: Option<String>,
    /// 通知特征 UUID（设备 → 主机）。
    #[serde(rename = "ProductReadUuid", default)]
    pub read_uuid: Option<String>,
    /// 写特征 UUID（主机 → 设备）。
    #[serde(rename = "ProductWriteUuid", default)]
    pub write_uuid: Option<String>,
    /// SPP 通道 UUID（经典蓝牙串口，本工程暂不用）。
    #[serde(rename = "ProductSPPUuid", default)]
    pub spp_uuid: Option<String>,
    #[serde(rename = "IsTWS", default)]
    pub is_tws: bool,
    #[serde(rename = "IsFirmwareUpdate", default)]
    pub is_firmware_update: bool,
    #[serde(rename = "IsFind", default)]
    pub is_find: u8,
    #[serde(rename = "IsSupportSport", default)]
    pub is_support_sport: u8,
    #[serde(rename = "IsSupportHeartRate", default)]
    pub is_support_heart_rate: u8,
    #[serde(rename = "IsSupportTranslation", default)]
    pub is_support_translation: u8,
    #[serde(rename = "IsDongle", default)]
    pub is_dongle: u8,
    #[serde(rename = "IsNearLink", default)]
    pub is_nearlink: u8,
    /// 耳机类型（1=头戴？2=…按源码枚举，`cap-matrix` 文档补全）。
    #[serde(rename = "HeadsetType", default)]
    pub headset_type: u8,
    #[serde(rename = "ProductImageLink", default)]
    pub image_link: Option<String>,
    #[serde(rename = "ProductManualLink", default)]
    pub manual_link: Option<String>,
}

/// 产品库里「缺值」有两种写法：字段缺失/null，以及**空字符串**（纯 USB-C 有线型号
/// 五个 UUID 字段全是 `""`）。统一按「缺失」处理。
fn non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|s| !s.is_empty())
}

impl Product {
    /// 可直接用于建连的 GATT 三元组；任一字段缺失（如纯 USB-C 有线型号）返回 `None`。
    pub fn gatt(&self) -> Option<Gatt> {
        Some(Gatt {
            service: non_empty(&self.service_uuid)?.to_owned(),
            notify: non_empty(&self.read_uuid)?.to_owned(),
            write: non_empty(&self.write_uuid)?.to_owned(),
        })
    }

    /// 广播里能看到的服务 UUID（16-bit 展开成 128-bit 全零基址形式）。
    pub fn advertised_uuid(&self) -> Option<&str> {
        self.search_uuid.as_deref()
    }
}

/// BLE 建连需要的三个 UUID。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gatt {
    pub service: String,
    pub notify: String,
    pub write: String,
}

/// 产品库的常用查询入口。
#[derive(Debug, Clone)]
pub struct ProductDb {
    products: Vec<Product>,
}

impl ProductDb {
    /// 加载内置产品库（返回一份拷贝）。
    ///
    /// 解析结果常驻进程：产品库是 1.06 MB JSON、345 条记录，而「支持的型号」搜索框
    /// 每敲一个字就查一次。旧写法每次调用都重新 `from_str` 整个文件，输入一卡一卡。
    /// 只想读的话用 [`ProductDb::shared`]，连这层拷贝都能省掉。
    pub fn builtin() -> Self {
        Self {
            products: Self::shared().products.clone(),
        }
    }

    /// 只读的全局产品库（进程内只解析一次，不拷贝）。
    pub fn shared() -> &'static ProductDb {
        static DB: std::sync::OnceLock<ProductDb> = std::sync::OnceLock::new();
        DB.get_or_init(|| {
            let products: Vec<Product> =
                serde_json::from_str(PRODUCTS_JSON).expect("内置产品库 JSON 必须可解析");
            ProductDb { products }
        })
    }

    pub fn len(&self) -> usize {
        self.products.len()
    }

    pub fn is_empty(&self) -> bool {
        self.products.is_empty()
    }

    pub fn all(&self) -> &[Product] {
        &self.products
    }

    /// 按广播 UUID 查型号（大小写不敏感）。
    pub fn by_advertised_uuid(&self, uuid: &str) -> Option<&Product> {
        let needle = uuid.trim().to_ascii_lowercase();
        self.products.iter().find(|p| {
            p.search_uuid
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case(&needle))
        })
    }

    /// 按控制服务 UUID 查型号（大小写不敏感）。
    pub fn by_service_uuid(&self, uuid: &str) -> Option<&Product> {
        self.products.iter().find(|p| {
            p.service_uuid
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case(uuid))
        })
    }

    /// 按型号名精确查。
    pub fn by_model(&self, model: &str) -> Option<&Product> {
        self.products.iter().find(|p| p.model == model)
    }
}

/// 由广播 UUID 推导控制服务 UUID 的**启发式**，仅供产品库里查不到时兜底。
///
/// 实测：345 条里 337 条符合本规则，3 条例外（`W800BT`/`W201BT`/`TWS2` 的
/// `…1200`→`48091200`，不补 `01`），5 条无 UUID（纯 USB-C 有线型号）。
/// 因此**产品库永远是首选**，本函数只作最后兜底，不作为事实来源。
pub fn heuristic_service_uuid(advertised: &str) -> Option<String> {
    let head = advertised.split('-').next()?;
    if head.len() != 8 {
        return None;
    }
    let tail = &head[4..];
    let six = format!("4809{tail}");
    let eight = if tail.ends_with("00") {
        format!("{}01", &six[..6])
    } else {
        six
    };
    Some(format!("{eight}-1a48-11e9-ab14-d663bd873d93"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 用户的适配目标：W820NB 双金标版。
    const TARGET: &str = "W820NB 双金标版";

    #[test]
    fn builtin_db_loads_every_record() {
        let db = ProductDb::builtin();
        assert_eq!(db.len(), 345, "产品库条数与解密结果一致");
    }

    #[test]
    fn target_model_has_expected_gatt() {
        let db = ProductDb::builtin();
        let p = db.by_model(TARGET).expect("型号必须存在");
        assert_eq!(p.search_uuid.as_deref(), Some("00007900-0000-1000-8000-00805f9b34fb"));
        let gatt = p.gatt().expect("应有完整 GATT 三元组");
        assert_eq!(gatt.service, "48097901-1a48-11e9-ab14-d663bd873d93");
        assert_eq!(gatt.notify, "48090001-1a48-11e9-ab14-d663bd873d93");
        assert_eq!(gatt.write, "48090002-1a48-11e9-ab14-d663bd873d93");
        // 该型号没有 TWS 分体、也没有固件 OTA 入口（产品库原值）。
        assert!(!p.is_tws);
        assert!(!p.is_firmware_update);
    }

    #[test]
    fn lookup_by_advertised_uuid_is_case_insensitive() {
        let db = ProductDb::builtin();
        let p = db
            .by_advertised_uuid("00007900-0000-1000-8000-00805F9B34FB")
            .expect("广播 UUID 必须能反查型号");
        assert_eq!(p.model, TARGET);
    }

    #[test]
    fn lookup_by_service_uuid_works() {
        let db = ProductDb::builtin();
        let p = db
            .by_service_uuid("48097901-1a48-11e9-ab14-d663bd873d93")
            .expect("服务 UUID 必须能反查型号");
        assert_eq!(p.model, TARGET);
    }

    /// 读写特征**不是**全型号同一对：13 个老型号用 `…02`/`…03`。
    /// 这条测试锁住「必须从产品库取，不许写死」。
    #[test]
    fn read_write_uuids_are_not_universal() {
        let db = ProductDb::builtin();
        let legacy = db.by_model("W380NB").expect("W380NB 必须在库内");
        let gatt = legacy.gatt().expect("应有 GATT");
        assert_eq!(gatt.notify, "48090202-1a48-11e9-ab14-d663bd873d93");
        assert_eq!(gatt.write, "48090203-1a48-11e9-ab14-d663bd873d93");
        let modern = db.by_model(TARGET).unwrap().gatt().unwrap();
        assert_ne!(gatt.notify, modern.notify);
    }

    #[test]
    fn wired_only_models_have_no_gatt() {
        let db = ProductDb::builtin();
        let p = db.by_model("P180 USB-C").expect("P180 USB-C 在库内");
        assert!(p.gatt().is_none(), "纯 USB-C 型号没有 BLE 三元组");
    }

    #[test]
    fn heuristic_matches_the_documented_majority() {
        assert_eq!(
            heuristic_service_uuid("00007900-0000-1000-8000-00805f9b34fb").as_deref(),
            Some("48097901-1a48-11e9-ab14-d663bd873d93")
        );
        assert_eq!(
            heuristic_service_uuid("00003800-0000-1000-8000-00805f9b34fb").as_deref(),
            Some("48093801-1a48-11e9-ab14-d663bd873d93")
        );
    }

    #[test]
    fn manufacturer_id_matches_apk_constant() {
        assert_eq!(EDIFIER_MANUFACTURER_ID, 2016);
    }
}
