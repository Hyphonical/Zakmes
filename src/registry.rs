#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
	Text,
	Data,
	Encoding,
}

impl Category {
	pub fn slug(&self) -> &'static str {
		match self {
			Category::Text => "text",
			Category::Data => "data",
			Category::Encoding => "encoding",
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			Category::Text => "Text",
			Category::Data => "Data",
			Category::Encoding => "Encoding",
		}
	}

	pub fn all() -> &'static [Category] {
		&[Category::Text, Category::Data, Category::Encoding]
	}
}

#[derive(Debug, Clone)]
pub struct ToolMeta {
	pub id: &'static str,
	pub name: &'static str,
	pub description: &'static str,
	pub icon: &'static icondata_core::IconData,
	pub category: Category,
	pub keywords: &'static [&'static str],
}

impl ToolMeta {
	pub fn path(&self) -> String {
		format!("/{}/{}", self.category.slug(), self.id)
	}
}

pub fn all_tools() -> Vec<&'static ToolMeta> {
	vec![
		&crate::tools::json_viewer::META,
		&crate::tools::base64_codec::META,
		&crate::tools::text_analyzer::META,
	]
}
