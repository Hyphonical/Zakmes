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

	pub fn from_slug(slug: &str) -> Option<Self> {
		match slug {
			"text" => Some(Category::Text),
			"data" => Some(Category::Data),
			"encoding" => Some(Category::Encoding),
			"web" => Some(Category::Web),
			"media" => Some(Category::Media),
			_ => None,
		}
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
		// Text
		&crate::tools::text::text_analyzer::META,
		&crate::tools::text::case_converter::META,
		&crate::tools::text::diff_viewer::META,
		&crate::tools::text::lorem_generator::META,
		// Data
		&crate::tools::data::json_viewer::META,
		&crate::tools::data::uuid_generator::META,
		&crate::tools::data::hash_generator::META,
		// Encoding
		&crate::tools::encoding::base64_codec::META,
		&crate::tools::encoding::url_encoder::META,
		&crate::tools::encoding::jwt_decoder::META,
		&crate::tools::encoding::number_base_converter::META,
		&crate::tools::encoding::password_generator::META,
		// Web
		&crate::tools::web::color_converter::META,
		// Media
		&crate::tools::media::image_converter::META,
	]
}
