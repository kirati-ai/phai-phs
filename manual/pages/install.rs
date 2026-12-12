use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

pub const SERVER: &str = r##"cp ร้าน.pub /etc/phs/keys/
cp shop.phsa /var/lib/phs/sites/shop.phsa
cat > /etc/phs/sites/shop.toml <<EOF
listen = "127.0.0.1:9001"   # nginx หรือ Apache ส่งต่อมาที่นี่
fastcgi = true
EOF"##;
