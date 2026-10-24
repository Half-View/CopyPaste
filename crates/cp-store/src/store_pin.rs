use super::{Clauses, Filter, Point, Store, page_columns};
use crate::Result;
use rusqlite::{OptionalExtension, params};

pub const PINNED_RANK: &str = "COALESCE(items.pinned_rank, items.id)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMove {
    Up,
    Down,
}

#[must_use]
pub fn pins_in_their_place(filter: &Filter) -> bool {
    filter.pinned_only
        && filter.query.is_none()
        && filter.label_query.is_none()
        && filter.kinds.is_empty()
        && filter.exclude_kinds.is_empty()
        && filter.apps.is_empty()
        && filter.exclude_apps.is_empty()
        && filter.colors.is_empty()
        && filter.since.is_none()
}

pub(crate) fn pinned_page_sql(clauses: &Clauses, key: &str) -> String {
    format!(
        "SELECT {}, '', page.key, '', items.group_key, 0
         FROM (SELECT items.id AS id, {key} AS key {}
               ORDER BY {key} ASC, items.id ASC LIMIT ?) AS page
         JOIN items ON items.id = page.id
         ORDER BY page.key ASC, page.id ASC",
        page_columns(),
        clauses.source()
    )
}

impl Store {
    pub fn set_pinned(&self, id: i64, pinned: bool, at: i64) -> Result<()> {
        if pinned {
            let next = self.next_pinned_rank()?;
            self.db.execute(
                "UPDATE items SET pinned = 1, pinned_rank = ?2, updated_at = ?3 WHERE id = ?1",
                params![id, next, at],
            )?;
        } else {
            self.db.execute(
                "UPDATE items SET pinned = 0, pinned_rank = NULL, updated_at = ?2 WHERE id = ?1",
                params![id, at],
            )?;
        }
        Ok(())
    }

    pub(crate) fn next_pinned_rank(&self) -> Result<i64> {
        let highest: Option<i64> = self.db.query_row(
            "SELECT MAX(pinned_rank) FROM items WHERE pinned = 1 AND deleted_at IS NULL",
            [],
            |row| row.get(0),
        )?;
        Ok(highest.unwrap_or(0) + 1)
    }

    /// The `index`-th pinned item in pin order (0 = first).
    pub fn nth_pinned(&self, index: usize) -> Result<Option<i64>> {
        let Ok(offset) = i64::try_from(index) else {
            return Ok(None);
        };
        let sql = format!(
            "SELECT id FROM items
             WHERE pinned = 1 AND deleted_at IS NULL
             ORDER BY {PINNED_RANK} ASC, id ASC
             LIMIT 1 OFFSET ?1"
        );
        self.db
            .query_row(&sql, [offset], |row| row.get(0))
            .optional()
            .map_err(Into::into)
    }

    pub fn move_pinned(&self, id: i64, toward: PinMove, at: i64) -> Result<bool> {
        let Some(here) = self.pinned_place(id)? else {
            return Ok(false);
        };
        let neighbour = match toward {
            PinMove::Up => self.pinned_before(here)?,
            PinMove::Down => self.pinned_after(here)?,
        };
        let Some((other, other_rank)) = neighbour else {
            return Ok(false);
        };
        let point = Point::open(&self.db, "shift")?;
        self.db.execute(
            "UPDATE items SET pinned_rank = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, other_rank, at],
        )?;
        self.db.execute(
            "UPDATE items SET pinned_rank = ?2, updated_at = ?3 WHERE id = ?1",
            params![other, here, at],
        )?;
        point.keep()?;
        Ok(true)
    }

    fn pinned_place(&self, id: i64) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                "SELECT pinned_rank FROM items
                 WHERE id = ?1 AND pinned = 1 AND deleted_at IS NULL",
                [id],
                |row| row.get::<_, Option<i64>>(0),
            )
            .optional()?
            .flatten())
    }

    fn pinned_before(&self, rank: i64) -> Result<Option<(i64, i64)>> {
        self.db
            .query_row(
                "SELECT id, pinned_rank FROM items
                 WHERE pinned = 1 AND deleted_at IS NULL AND pinned_rank < ?1
                 ORDER BY pinned_rank DESC, id DESC
                 LIMIT 1",
                [rank],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(Into::into)
    }

    fn pinned_after(&self, rank: i64) -> Result<Option<(i64, i64)>> {
        self.db
            .query_row(
                "SELECT id, pinned_rank FROM items
                 WHERE pinned = 1 AND deleted_at IS NULL AND pinned_rank > ?1
                 ORDER BY pinned_rank ASC, id ASC
                 LIMIT 1",
                [rank],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(Into::into)
    }
}
