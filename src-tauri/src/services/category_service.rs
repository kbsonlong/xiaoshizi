use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::category::Category;
use crate::repositories::category_repository::CategoryRepository;

pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: CategoryRepository::new(db),
        }
    }

    pub fn get_categories(&self) -> AppResult<Vec<Category>> {
        self.repo.get_all()
    }
}
