use clap::{Parser, ValueEnum};
use pdf_oxide::api::Pdf;
use pdf_oxide::rendering::{ImageFormat, RenderOptions};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "Export PDF pages as JPEG images")]
struct Args {
    /// 输入 PDF 文件路径
    #[arg(short = 'i', long)]
    input: PathBuf,

    /// 起始页码 (从 1 开始)
    #[arg(short = 'f', long, default_value_t = 1)]
    first: usize,

    /// 结束页码 (包含，默认到最后一页)
    #[arg(short = 'l', long)]
    last: Option<usize>,

    /// 输出图片格式
    #[arg(long, value_enum, default_value = "png")]
    format: OutputFormat,

    /// 渲染 DPI
    #[arg(long, default_value_t = 300)]
    dpi: u32,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum OutputFormat {
    Png,
    Jpeg,
}

impl OutputFormat {
    fn to_image_format(self) -> ImageFormat {
        match self {
            OutputFormat::Png => ImageFormat::Png,
            OutputFormat::Jpeg => ImageFormat::Jpeg,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            OutputFormat::Png => "png",
            OutputFormat::Jpeg => "jpg",
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // 1. 打开 PDF
    let mut pdf = Pdf::open(&args.input)?;

    // ✅ 修复点：page_count() 返回 Result<usize, pdf_oxide::Error>
    //    用 ? 传播错误并拿到 usize
    let total_pages = pdf.page_count()?;

    if total_pages == 0 {
        eprintln!("错误: PDF 文件没有页面");
        std::process::exit(1);
    }

    // 2. 校验并调整页面范围
    let first = args.first.max(1);
    let last = args.last.unwrap_or(total_pages).min(total_pages);

    if first > last {
        eprintln!("错误: 起始页 {} 不能大于结束页 {}", first, last);
        std::process::exit(1);
    }

    // 3. 计算导出数量，确定文件名数字位数
    let export_count = last - first + 1;
    let digits = export_count.to_string().len();

    println!(
        "PDF 共 {} 页，将导出第 {} 页到第 {} 页，共 {} 张图片 (文件名数字位数: {})",
        total_pages, first, last, export_count, digits
    );

    // 4. 配置渲染选项：格式与 DPI 由命令行指定
    let mut render_options = RenderOptions::with_dpi(args.dpi);
    render_options.format = args.format.to_image_format();

    // 5. 循环渲染并保存
    for page_num in first..=last {
        let page_index = page_num - 1; // pdf_oxide 页码从 0 开始

        let image = match pdf.render_page(page_index, Some(&render_options)) {
            Ok(img) => img,
            Err(e) => {
                eprintln!("渲染第 {} 页失败: {}", page_num, e);
                continue;
            }
        };

        let export_index = page_num - first + 1;
        let filename = format!(
            "page_{:0width$}.{}",
            export_index,
            args.format.extension(),
            width = digits
        );

        if let Err(e) = image.save(&filename) {
            eprintln!("保存 {} 失败: {}", filename, e);
        } else {
            println!("已导出: {}", filename);
        }
    }

    Ok(())
}
