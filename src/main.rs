// 导入iced框架中用于构建界面组件的相关模块，包含列布局、容器、水平间隔、行布局、文本以及文本编辑器等组件
use iced::widget::{
    button, column, container, horizontal_space, pick_list, row, text, text_editor,
};
// 导入iced框架的核心部分，如执行器、应用程序特性、命令、长度单位、设置以及主题等类型和特性，用于实现应用的各种功能和配置
use iced::{application, highlighter, Element, Font, Length, Task, Theme};
use std::ffi;
// 导入标准库中用于表示I/O操作错误类型的枚举，方便处理文件读取等I/O操作时出现的不同错误情况
use std::io::ErrorKind;
// 导入标准库中处理文件路径相关的类型，Path用于抽象表示文件路径，PathBuf用于可增长的路径对象，便于操作文件路径
use std::path::{Path, PathBuf};
// 导入用于原子引用计数的Arc类型，在多线程或异步操作中共享数据时保证线程安全，这里用于共享文件内容字符串
use std::sync::Arc;

fn main() -> iced::Result {
    // 通过调用Editor结构体实现的run方法，并传入默认的应用设置来启动文本编辑器应用
    // Editor结构体实现了Application特性，具备了作为一个iced框架应用的能力
    println!(
        "Font loaded: {:?}",
        include_bytes!("../icon_fonts/text_editor_icon.ttf").len()
    );
    application(Editor::title, Editor::update, Editor::view)
        .theme(Editor::theme)
        .font(include_bytes!("../icon_fonts/text_editor_icon.ttf").as_slice())
        .run_with(Editor::new)
}

// 定义Editor结构体，用于表示文本编辑器的状态
struct Editor {
    // 存储文本编辑器中的文本内容，使用text_editor::Content类型来管理文本相关操作，比如插入、删除文字等
    content: text_editor::Content,
    // 用于记录在文件加载等操作过程中可能出现的错误情况，是一个可选类型，初始化为None表示暂无错误
    error: Option<Error>,
    path: Option<PathBuf>,
    theme: highlighter::Theme,
}

// 定义Message枚举类型，用于表示应用可以处理的不同消息，这些消息会触发相应的状态更新或操作
#[derive(Debug, Clone)]
enum Message {
    // 用于处理文本编辑器中的编辑操作，比如用户输入、删除文字等操作会转化为对应的text_editor::Action，通过此消息传递给应用进行处理
    Edit(text_editor::Action),
    // 用于处理文件加载操作的结果，加载文件完成后会根据成功（返回Arc<String>表示文件内容字符串）或失败（返回Error）的情况通过此消息告知应用
    FileOpened(Result<(PathBuf, Arc<String>), Error>),
    FileSaved(Result<PathBuf, Error>),
    Open,
    New,
    Save,
    ThemeSelected(highlighter::Theme),
}

fn icon<'a, Message>(unicode_point: char) -> Element<'a, Message> {
    const ICON_FONT: Font = Font::with_name("text_editor_icon");
    text(unicode_point).font(ICON_FONT).into()
}

fn new_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{F04A}')
}

fn save_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{F067}')
}

fn open_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{F4C2}')
}
// 为Editor结构体实现Application特性，使其符合iced框架中应用的规范，定义应用的各种行为和属性
impl Editor {
    // new方法用于创建Editor实例以及初始化相关的异步操作
    fn new() -> (Self, Task<Message>) {
        (
            // 创建一个Editor结构体实例，初始化文本内容为空（使用text_editor::Content::new()），错误信息初始化为None
            Self {
                // content: text_editor::Content::with_text(include_str!("./main.rs")),  // 这行代码被注释了，如果取消注释，可以用当前main.rs文件的内容初始化编辑器文本内容
                content: text_editor::Content::new(),
                path: None,
                error: None,
                theme: highlighter::Theme::SolarizedDark,
            },
            // 使用Task::perform发起一个异步操作，调用load_file函数并传入默认文件路径（通过default_load_file函数获取）来加载文件内容
            // 当异步操作完成后会发送Message::FileOpened消息来通知应用更新状态
            Task::perform(load_file(default_load_file()), Message::FileOpened),
        )
    }

    // title方法返回应用程序在界面上显示的标题，这里固定返回"Text Editor"字符串，作为编辑器应用在窗口标题栏等位置显示的名称
    fn title(&self) -> String {
        String::from("Text Editor")
    }

    // update方法根据接收到的不同消息来更新Editor的状态
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // 当收到Edit消息时，表示有文本编辑操作发生
            Message::Edit(action) => {
                // 调用text_editor::Content的perform方法执行相应的文本编辑操作，更新编辑器中的文本内容
                self.content.perform(action);
                // 返回Task::none()表示没有额外的异步操作需要执行，仅完成了文本内容的更新
                Task::none()
            }
            // 当收到FileOpened消息且文件加载成功时（Ok(contents)）
            Message::FileOpened(Ok((path, contents))) => {
                // 将编辑器的文本内容更新为加载到的文件内容，通过text_editor::Content::with_text方法重新设置文本内容
                self.content = text_editor::Content::with_text(&contents);
                self.path = Some(path);
                // 返回Task::none()表示此时没有其他异步操作需要执行，已完成文件内容加载到编辑器的操作
                Task::none()
            }
            // 当收到FileOpened消息但文件加载失败时（Err(error)）
            Message::FileOpened(Err(error)) => {
                // 将错误信息记录到Editor结构体的error字段中，以便后续可能的错误提示或处理
                self.error = Some(error);
                // 返回Task::none()表示没有额外的异步操作需要执行，只是记录了错误情况
                Task::none()
            }
            Message::Open => Task::perform(pick_file(), Message::FileOpened),
            Message::New => {
                self.content = text_editor::Content::new();
                self.path = None;
                Task::none()
            }
            Message::Save => {
                let contents = self.content.text();
                Task::perform(save_file(self.path.clone(), contents), Message::FileSaved)
            }
            Message::FileSaved(Ok(path)) => {
                self.path = Some(path);
                Task::none()
            }
            Message::FileSaved(Err(error)) => {
                self.error = Some(error);
                Task::none()
            }
            Message::ThemeSelected(theme) => {
                self.theme = theme;
                Task::none()
            }
        }
    }

    // view方法用于构建应用的界面视图，通过组合多个iced框架的组件来呈现编辑器的外观
    fn view(&self) -> Element<'_, Message> {
        let controls = row![
            button(open_icon()).on_press(Message::Open),
            button(new_icon()).on_press(Message::New),
            button(save_icon()).on_press(Message::Save),
            horizontal_space(),
            pick_list(
                highlighter::Theme::ALL,
                Some(self.theme),
                Message::ThemeSelected
            ),
        ]
        .spacing(10);

        // 创建input_content，使用text_editor组件绑定当前的文本内容，并设置当有编辑操作时发送Message::Edit消息，同时设置其高度填充可用空间
        let input_content = text_editor(&self.content)
            .on_action(Message::Edit)
            .height(Length::Fill)
            .highlight(
                self.path
                    .as_deref()
                    .and_then(Path::extension)
                    .and_then(ffi::OsStr::to_str)
                    .unwrap_or("rs"),
                self.theme,
            );
        // 获取文本内容的光标位置信息，计算出行号和列号（注意索引从0开始，所以加1显示），创建一个显示当前行号和列号的文本组件
        let position = {
            let (line, column) = &self.content.cursor_position();
            text(format!("{}:{}", line + 1, column + 1))
        };
        let file_path = if let Some(Error::IOFailed(error)) = self.error.as_ref() {
            text(error.to_string())
        } else {
            match self.path.as_deref().and_then(Path::to_str) {
                Some(path) => text(path).size(15),
                None => text("New File"),
            }
        };
        // 将水平间隔组件和显示光标位置信息的文本组件组合成一行，形成状态栏组件，用于在界面底部显示当前光标位置信息
        let status_bar = row!(file_path, horizontal_space(), position);
        // 将input_content（文本编辑区域）和status_bar（状态栏）放入垂直布局组件中，再用容器组件包裹并设置一定的内边距
        container(column![controls, input_content, status_bar])
            .padding(5)
            .into()
    }

    // theme方法指定了应用程序采用的主题风格，这里固定返回Theme::Dark，表示文本编辑器应用将以暗色主题展示界面
    fn theme(&self) -> iced::Theme {
        if self.theme.is_dark() {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

// 定义Error枚举类型，用于表示应用中特定的错误类型，目前只包含了IOFailed情况，用于记录文件读取等I/O操作出现错误时的ErrorKind
#[derive(Debug, Clone)]
enum Error {
    IOFailed(ErrorKind),
    DialogClosed,
}

// 异步函数，用于从指定的文件路径读取文件内容并转换为Arc<String>类型返回，如果读取过程中出现错误，则将错误转换为应用定义的Error类型（具体是IOFailed情况）返回
// 利用了tokio的异步文件读取功能（tokio::fs::read_to_string）来实现异步加载文件内容的操作
async fn load_file(path: impl AsRef<Path>) -> Result<(PathBuf, Arc<String>), Error> {
    let contents = tokio::fs::read_to_string(path.as_ref())
        .await
        .map(Arc::new)
        .map_err(|error| Error::IOFailed(error.kind()))?;
    Ok((path.as_ref().to_path_buf(), contents))
}

// 函数用于生成默认的文件加载路径，通过获取当前项目的根目录（利用env!("CARGO_MANIFEST_DIR")）并拼接上相对路径src/main.rs，构建出一个PathBuf类型的文件路径
// 通常用于首次启动应用时尝试加载默认的示例文件内容到编辑器中（虽然当前代码中注释掉了直接用这个默认文件内容初始化编辑器文本内容的部分）
fn default_load_file() -> PathBuf {
    PathBuf::from(format!("{}/src/main.rs", env!("CARGO_MANIFEST_DIR")))
}

async fn pick_file() -> Result<(PathBuf, Arc<String>), Error> {
    let file_path = rfd::AsyncFileDialog::new()
        .set_title("Choose a file")
        .pick_file()
        .await
        .ok_or(Error::DialogClosed)
        .map(|file_handle| file_handle.path().to_owned())?;
    load_file(file_path).await
}

async fn save_file(path: Option<PathBuf>, contents: String) -> Result<PathBuf, Error> {
    let path = if let Some(path) = path {
        path
    } else {
        rfd::AsyncFileDialog::new()
            .set_title("save a file.")
            .save_file()
            .await
            .ok_or(Error::DialogClosed)
            .map(|file_handle| file_handle.path().to_owned())?
    };
    tokio::fs::write(&path, contents)
        .await
        .map_err(|error| Error::IOFailed(error.kind()))?;
    Ok(path)
}
