#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
	Text,
	Data,
	Encoding,
	Web,
	Media,
}

impl Category {
	pub fn slug(&self) -> &'static str {
		match self {
			Category::Text => "text",
			Category::Data => "data",
			Category::Encoding => "encoding",
			Category::Web => "web",
			Category::Media => "media",
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			Category::Text => "Text",
			Category::Data => "Data",
			Category::Encoding => "Encoding",
			Category::Web => "Web",
			Category::Media => "Media",
		}
	}

	pub fn all() -> &'static [Category] {
		&[
			Category::Text,
			Category::Data,
			Category::Encoding,
			Category::Web,
			Category::Media,
		]
	}
}

#[derive(Debug, Clone)]
pub struct ToolMeta {
	pub id: &'static str,
	pub name: &'static str,
	pub description: &'static str,
	pub icon: &'static str,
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
        // Text
        &crate::tools::diff_viewer::META,
        &crate::tools::text_analyzer::META,
        // Data
        &crate::tools::json_viewer::META,
        &crate::tools::uuid_generator::META,
        &crate::tools::hash_generator::META,
        // Encoding
        &crate::tools::base64_codec::META,
        &crate::tools::url_encoder::META,
        // Web
        &crate::tools::color_converter::META,
        &crate::tools::lorem_generator::META,
    ]
}
