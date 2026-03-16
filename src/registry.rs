#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
	Text,
	Data,
	Encoding,
	Web,
	Media,
	Time,
	Security,
	DevOps,
}

impl Category {
	pub fn slug(&self) -> &'static str {
		match self {
			Category::Text => "text",
			Category::Data => "data",
			Category::Encoding => "encoding",
			Category::Web => "web",
			Category::Media => "media",
			Category::Time => "time",
			Category::Security => "security",
			Category::DevOps => "devops",
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			Category::Text => "Text",
			Category::Data => "Data",
			Category::Encoding => "Encoding",
			Category::Web => "Web",
			Category::Media => "Media",
			Category::Time => "Time",
			Category::Security => "Security",
			Category::DevOps => "DevOps",
		}
	}

	pub fn all() -> &'static [Category] {
		&[
			Category::Text,
			Category::Data,
			Category::Encoding,
			Category::Web,
			Category::Media,
			Category::Time,
			Category::Security,
			Category::DevOps,
		]
	}

	pub fn from_slug(slug: &str) -> Option<Self> {
		match slug {
			"text" => Some(Category::Text),
			"data" => Some(Category::Data),
			"encoding" => Some(Category::Encoding),
			"web" => Some(Category::Web),
			"media" => Some(Category::Media),
			"time" => Some(Category::Time),
			"security" => Some(Category::Security),
			"devops" => Some(Category::DevOps),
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
	pub connectivity: Connectivity,
}

impl ToolMeta {
	pub fn path(&self) -> String {
		format!("/{}/{}", self.category.slug(), self.id)
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connectivity {
	/// No network needed. Everything runs locally.
	Offline,
	/// Downloads assets (models, wordlists) but your data stays local.
	AssetsOnly,
	/// Requires a network connection for core functionality.
	Online,
}

impl Connectivity {
	pub fn label(self) -> &'static str {
		match self {
			Self::Offline => "Fully offline",
			Self::AssetsOnly => "Downloads assets · your data stays local",
			Self::Online => "Requires internet",
		}
	}

	pub fn icon_color(self) -> &'static str {
		match self {
			Self::Offline => "var(--success-fg)",
			Self::AssetsOnly => "var(--attention-fg)",
			Self::Online => "var(--fg-muted)",
		}
	}
}

pub fn all_tools() -> Vec<&'static ToolMeta> {
	vec![
		// Text
		&crate::tools::text::text_analyzer::META,
		&crate::tools::text::case_converter::META,
		&crate::tools::text::diff_viewer::META,
		&crate::tools::text::lorem_generator::META,
		&crate::tools::text::string_escape::META,
		&crate::tools::text::regex_tester::META,
		&crate::tools::text::markdown_preview::META,
		// Data
		&crate::tools::data::json_viewer::META,
		&crate::tools::data::uuid_generator::META,
		&crate::tools::data::hash_generator::META,
		&crate::tools::data::serialization_converter::META,
		// Encoding
		&crate::tools::encoding::base64_codec::META,
		&crate::tools::encoding::url_encoder::META,
		&crate::tools::encoding::jwt_decoder::META,
		&crate::tools::encoding::number_base_converter::META,
		&crate::tools::encoding::password_generator::META,
		&crate::tools::encoding::qr_generator::META,
		&crate::tools::encoding::qr_decoder::META,
		// Web
		&crate::tools::web::color_converter::META,
		&crate::tools::web::unit_converter::META,
		// Media
		&crate::tools::media::image_converter::META,
		&crate::tools::media::image_optimizer::META,
		&crate::tools::media::bg_remover::META,
		&crate::tools::media::image_resizer::META,
		&crate::tools::media::exif_viewer::META,
		// Time
		&crate::tools::time::timestamp_converter::META,
		// Security
		&crate::tools::security::totp_authenticator::META,
		// DevOps
		&crate::tools::devops::docker_compose::META,
		&crate::tools::devops::chmod_calculator::META,
	]
}
