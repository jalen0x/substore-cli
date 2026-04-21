use clap::{Args, Parser, Subcommand, ValueEnum};
use reqwest::Method;
use reqwest::blocking::{Client, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::fmt::{self, Display};
use std::fs;
use std::path::{Path, PathBuf};
use url::Url;

const DEFAULT_BASE_URL: &str = "https://sub-store.jalenx.me/78giuJ4CgZXWFemjHD9Z";
const CONFIG_DIR_NAME: &str = ".substore";
const CONFIG_FILE_NAME: &str = "config.toml";

fn main() {
    let cli = Cli::parse();

    match run(cli) {
        Ok(Some(value)) => print_success(value),
        Ok(None) => {}
        Err(err) => print_error(err),
    }
}

fn run(cli: Cli) -> CliResult<Option<Value>> {
    match cli.command {
        Command::Init(args) => init_command(args, cli.json),
        other => {
            let config = load_config()?;
            let base = resolve_base_url(cli.base_url.as_deref(), &config);
            let api = Api::new(base.value.clone(), cli.json)?;

            match other {
                Command::Doctor => doctor_command(&api, &base),
                Command::Resolve { command } => resolve_command(command),
                Command::Subs { command } => subs_command(&api, command),
                Command::Collections { command } => collections_command(&api, command),
                Command::Artifacts { command } => artifacts_command(&api, command),
                Command::Files { command } => files_command(&api, command),
                Command::Modules { command } => modules_command(&api, command),
                Command::Settings { command } => settings_command(&api, command),
                Command::Tokens { command } => tokens_command(&api, command),
                Command::Archives { command } => archives_command(&api, command),
                Command::Sync { command } => sync_command(&api, command),
                Command::Sort { command } => sort_command(&api, command),
                Command::Preview { command } => preview_command(&api, command),
                Command::Parse { command } => parse_command(&api, command),
                Command::Utils { command } => utils_command(&api, command),
                Command::Storage { command } => storage_command(&api, command),
                Command::Request(args) => request_command(&api, args),
                Command::Init(_) => unreachable!(),
            }
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "substore", version, about = "CLI for the Sub-Store API")]
struct Cli {
    #[arg(long, global = true, help = "Emit stable JSON envelopes")]
    json: bool,
    #[arg(long, global = true, help = "Override the Sub-Store base URL")]
    base_url: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Init(InitArgs),
    Doctor,
    Resolve {
        #[command(subcommand)]
        command: ResolveCommand,
    },
    Subs {
        #[command(subcommand)]
        command: SubsCommand,
    },
    Collections {
        #[command(subcommand)]
        command: CollectionsCommand,
    },
    Artifacts {
        #[command(subcommand)]
        command: ArtifactsCommand,
    },
    Files {
        #[command(subcommand)]
        command: FilesCommand,
    },
    Modules {
        #[command(subcommand)]
        command: ModulesCommand,
    },
    Settings {
        #[command(subcommand)]
        command: SettingsCommand,
    },
    Tokens {
        #[command(subcommand)]
        command: TokensCommand,
    },
    Archives {
        #[command(subcommand)]
        command: ArchivesCommand,
    },
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    Sort {
        #[command(subcommand)]
        command: SortCommand,
    },
    Preview {
        #[command(subcommand)]
        command: PreviewCommand,
    },
    Parse {
        #[command(subcommand)]
        command: ParseCommand,
    },
    Utils {
        #[command(subcommand)]
        command: UtilsCommand,
    },
    Storage {
        #[command(subcommand)]
        command: StorageCommand,
    },
    Request(RequestArgs),
}

#[derive(Args, Debug)]
struct InitArgs {
    #[arg(long, help = "Base URL for the Sub-Store backend")]
    base_url: String,
}

#[derive(Subcommand, Debug)]
enum ResolveCommand {
    Url(ResolveUrlArgs),
}

#[derive(Args, Debug)]
struct ResolveUrlArgs {
    url: String,
}

#[derive(Subcommand, Debug)]
enum SubsCommand {
    List,
    Get(NameArg),
    Create(BodyFileArgs),
    Update(UpdateArgs),
    Replace(BodyFileArgs),
    Delete(DeleteArgs),
    Flow(FlowArgs),
    Download(TransferArgs),
    Share(TransferArgs),
    ServerDetails(NameOutputArgs),
    Monitor(MonitorArgs),
}

#[derive(Subcommand, Debug)]
enum CollectionsCommand {
    List,
    Get(NameArg),
    Create(BodyFileArgs),
    Update(UpdateArgs),
    Replace(BodyFileArgs),
    Delete(DeleteArgs),
    Download(TransferArgs),
    Share(TransferArgs),
    ServerDetails(NameOutputArgs),
    Monitor(MonitorArgs),
}

#[derive(Subcommand, Debug)]
enum ArtifactsCommand {
    List,
    Get(NameArg),
    Create(BodyFileArgs),
    Update(UpdateArgs),
    Replace(BodyFileArgs),
    Delete(DeleteArgs),
    Restore(DryRunArgs),
}

#[derive(Subcommand, Debug)]
enum FilesCommand {
    List(FileListArgs),
    Get(NameArg),
    Content(FileContentArgs),
    Share(FileContentArgs),
    Create(BodyFileArgs),
    Update(UpdateArgs),
    Replace(BodyFileArgs),
    Delete(DeleteArgs),
}

#[derive(Subcommand, Debug)]
enum ModulesCommand {
    List,
    Get(NameArg),
    Create(BodyFileArgs),
    Update(UpdateArgs),
    Replace(BodyFileArgs),
    Delete(DeleteArgs),
}

#[derive(Subcommand, Debug)]
enum SettingsCommand {
    Get,
    Update(BodyFileArgs),
}

#[derive(Subcommand, Debug)]
enum TokensCommand {
    List(TokenListArgs),
    Create(BodyFileArgs),
    Delete(TokenDeleteArgs),
}

#[derive(Subcommand, Debug)]
enum ArchivesCommand {
    List,
    Get(IdArg),
    Delete(IdDryRunArgs),
    Restore(IdDryRunArgs),
}

#[derive(Subcommand, Debug)]
enum SyncCommand {
    Artifacts(DryRunArgs),
    Artifact(NameDryRunArgs),
}

#[derive(Subcommand, Debug)]
enum SortCommand {
    Subs(BodyFileArgs),
    Collections(BodyFileArgs),
    Artifacts(BodyFileArgs),
    Files(BodyFileArgs),
    Tokens(BodyFileArgs),
    Archives(BodyFileArgs),
}

#[derive(Subcommand, Debug)]
enum PreviewCommand {
    Sub(PreviewArgs),
    Collection(PreviewArgs),
    File(PreviewArgs),
}

#[derive(Subcommand, Debug)]
enum ParseCommand {
    Proxy(BodyFileArgs),
    Rule(BodyFileArgs),
}

#[derive(Subcommand, Debug)]
enum UtilsCommand {
    Env,
    Backup(BackupArgs),
    Refresh(DryRunArgs),
    NodeInfo(NodeInfoArgs),
}

#[derive(Subcommand, Debug)]
enum StorageCommand {
    Export(OutputOnlyArgs),
    Restore(BodyFileArgs),
}

#[derive(Args, Debug)]
struct NameArg {
    name: String,
}

#[derive(Args, Debug)]
struct IdArg {
    id: String,
}

#[derive(Args, Debug)]
struct BodyFileArgs {
    #[arg(long, help = "Read the request body from a JSON file")]
    body_file: PathBuf,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct UpdateArgs {
    name: String,
    #[arg(long, help = "Read the request body from a JSON file")]
    body_file: PathBuf,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum DeleteMode {
    Permanent,
    Archive,
}

impl Display for DeleteMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeleteMode::Permanent => write!(f, "permanent"),
            DeleteMode::Archive => write!(f, "archive"),
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum TokenType {
    Sub,
    Col,
    File,
}

impl Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::Sub => write!(f, "sub"),
            TokenType::Col => write!(f, "col"),
            TokenType::File => write!(f, "file"),
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum BackupAction {
    Upload,
    Download,
}

impl Display for BackupAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackupAction::Upload => write!(f, "upload"),
            BackupAction::Download => write!(f, "download"),
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum BackupEncode {
    Plaintext,
    Base64,
}

impl Display for BackupEncode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackupEncode::Plaintext => write!(f, "plaintext"),
            BackupEncode::Base64 => write!(f, "base64"),
        }
    }
}

#[derive(Args, Debug)]
struct DeleteArgs {
    name: String,
    #[arg(long, default_value = "permanent")]
    mode: DeleteMode,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct IdDryRunArgs {
    id: String,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct NameDryRunArgs {
    name: String,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct DryRunArgs {
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug, Default)]
struct QueryArgs {
    #[arg(long = "query", value_parser = parse_key_val, help = "Add query parameters as key=value")]
    query: Vec<(String, String)>,
}

#[derive(Args, Debug)]
struct FlowArgs {
    name: String,
    #[arg(long, help = "Override the remote subscription URL")]
    url: Option<String>,
}

#[derive(Args, Debug)]
struct TransferArgs {
    name: String,
    #[arg(long, help = "Target platform, for example ClashMeta or Surge")]
    target: Option<String>,
    #[command(flatten)]
    query: QueryArgs,
    #[arg(long, help = "Write the output to a file instead of stdout")]
    out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct NameOutputArgs {
    name: String,
    #[arg(long, help = "Write the output to a file instead of stdout")]
    out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct MonitorArgs {
    name: String,
    nezha_index: String,
    #[arg(long, help = "Write the output to a file instead of stdout")]
    out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct FileListArgs {
    #[arg(long, help = "List full stored file entries including content")]
    whole: bool,
}

#[derive(Args, Debug)]
struct FileContentArgs {
    name: String,
    #[command(flatten)]
    query: QueryArgs,
    #[arg(long, help = "Write the output to a file instead of stdout")]
    out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct TokenListArgs {
    #[arg(long = "type")]
    token_type: Option<TokenType>,
    #[arg(long)]
    name: Option<String>,
}

#[derive(Args, Debug)]
struct TokenDeleteArgs {
    token: String,
    #[arg(long = "type")]
    token_type: TokenType,
    #[arg(long)]
    name: String,
    #[arg(long, default_value = "permanent")]
    mode: DeleteMode,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct PreviewArgs {
    #[arg(long, help = "Read the preview payload from a JSON file")]
    body_file: PathBuf,
    #[arg(long, help = "Output target platform, defaults to JSON")]
    target: Option<String>,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct BackupArgs {
    #[arg(long)]
    action: Option<BackupAction>,
    #[arg(long)]
    keep: Option<String>,
    #[arg(long)]
    encode: Option<BackupEncode>,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct NodeInfoArgs {
    #[arg(long, help = "Read the proxy node body from a JSON file")]
    body_file: PathBuf,
    #[arg(long)]
    lang: Option<String>,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

#[derive(Args, Debug)]
struct OutputOnlyArgs {
    #[arg(long, help = "Write the response to a file instead of stdout")]
    out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct RequestArgs {
    method: String,
    path: String,
    #[command(flatten)]
    query: QueryArgs,
    #[arg(long, help = "Read the JSON request body from a file")]
    body_file: Option<PathBuf>,
    #[arg(long, help = "Write non-JSON responses to a file instead of stdout")]
    out: Option<PathBuf>,
    #[arg(long, help = "Print the request instead of sending it")]
    dry_run: bool,
}

fn parse_key_val(input: &str) -> Result<(String, String), String> {
    let (key, value) = input
        .split_once('=')
        .ok_or_else(|| "expected key=value".to_string())?;
    Ok((key.to_string(), value.to_string()))
}

#[derive(Debug)]
struct Api {
    client: Client,
    base_url: String,
    json_output: bool,
}

impl Api {
    fn new(base_url: String, json_output: bool) -> CliResult<Self> {
        let client = Client::builder()
            .user_agent(format!("substore-cli/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|err| CliError::network(format!("failed to build HTTP client: {err}")))?;

        Ok(Self {
            client,
            base_url,
            json_output,
        })
    }

    fn url_for(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!(
                "{}/{}",
                self.base_url.trim_end_matches('/'),
                path.trim_start_matches('/')
            )
        }
    }

    fn request_json(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&Value>,
    ) -> CliResult<Value> {
        let mut request = self.client.request(method, self.url_for(path));
        if !query.is_empty() {
            request = request.query(query);
        }
        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request
            .send()
            .map_err(|err| CliError::network(format!("request failed: {err}")))?;

        handle_json_response(response)
    }

    fn request_text(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
    ) -> CliResult<String> {
        let mut request = self.client.request(method, self.url_for(path));
        if !query.is_empty() {
            request = request.query(query);
        }

        let response = request
            .send()
            .map_err(|err| CliError::network(format!("request failed: {err}")))?;

        handle_text_response(response)
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct Config {
    base_url: Option<String>,
}

#[derive(Debug)]
struct ResolvedBaseUrl {
    value: String,
    source: &'static str,
    config_path: PathBuf,
}

fn subs_command(api: &Api, command: SubsCommand) -> CliResult<Option<Value>> {
    match command {
        SubsCommand::List => json_read(api, "/api/subs", &[]),
        SubsCommand::Get(args) => json_read(api, &format!("/api/sub/{}", args.name), &[]),
        SubsCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/subs",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SubsCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            &format!("/api/sub/{}", args.name),
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SubsCommand::Replace(args) => json_body(
            api,
            Method::PUT,
            "/api/subs",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SubsCommand::Delete(args) => delete_resource(
            api,
            &format!("/api/sub/{}", args.name),
            args.mode,
            args.dry_run,
        ),
        SubsCommand::Flow(args) => {
            let mut query = Vec::new();
            if let Some(url) = args.url {
                query.push(("url".to_string(), url));
            }
            json_read(api, &format!("/api/sub/flow/{}", args.name), &query)
        }
        SubsCommand::Download(args) => text_read(
            api,
            &download_path(false, &args.name, args.target.as_deref()),
            &args.query.query,
            args.out,
        ),
        SubsCommand::Share(args) => text_read(
            api,
            &share_path(ShareResource::Sub, &args.name, args.target.as_deref()),
            &args.query.query,
            args.out,
        ),
        SubsCommand::ServerDetails(args) => text_read(
            api,
            &format!("/download/{}/api/v1/server/details", args.name),
            &[],
            args.out,
        ),
        SubsCommand::Monitor(args) => text_read(
            api,
            &format!(
                "/download/{}/api/v1/monitor/{}",
                args.name, args.nezha_index
            ),
            &[],
            args.out,
        ),
    }
}

fn collections_command(api: &Api, command: CollectionsCommand) -> CliResult<Option<Value>> {
    match command {
        CollectionsCommand::List => json_read(api, "/api/collections", &[]),
        CollectionsCommand::Get(args) => {
            json_read(api, &format!("/api/collection/{}", args.name), &[])
        }
        CollectionsCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/collections",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        CollectionsCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            &format!("/api/collection/{}", args.name),
            &[],
            &args.body_file,
            args.dry_run,
        ),
        CollectionsCommand::Replace(args) => json_body(
            api,
            Method::PUT,
            "/api/collections",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        CollectionsCommand::Delete(args) => delete_resource(
            api,
            &format!("/api/collection/{}", args.name),
            args.mode,
            args.dry_run,
        ),
        CollectionsCommand::Download(args) => text_read(
            api,
            &download_path(true, &args.name, args.target.as_deref()),
            &args.query.query,
            args.out,
        ),
        CollectionsCommand::Share(args) => text_read(
            api,
            &share_path(
                ShareResource::Collection,
                &args.name,
                args.target.as_deref(),
            ),
            &args.query.query,
            args.out,
        ),
        CollectionsCommand::ServerDetails(args) => text_read(
            api,
            &format!("/download/collection/{}/api/v1/server/details", args.name),
            &[],
            args.out,
        ),
        CollectionsCommand::Monitor(args) => text_read(
            api,
            &format!(
                "/download/collection/{}/api/v1/monitor/{}",
                args.name, args.nezha_index
            ),
            &[],
            args.out,
        ),
    }
}

fn artifacts_command(api: &Api, command: ArtifactsCommand) -> CliResult<Option<Value>> {
    match command {
        ArtifactsCommand::List => json_read(api, "/api/artifacts", &[]),
        ArtifactsCommand::Get(args) => json_read(api, &format!("/api/artifact/{}", args.name), &[]),
        ArtifactsCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/artifacts",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ArtifactsCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            &format!("/api/artifact/{}", args.name),
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ArtifactsCommand::Replace(args) => json_body(
            api,
            Method::PUT,
            "/api/artifacts",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ArtifactsCommand::Delete(args) => delete_resource(
            api,
            &format!("/api/artifact/{}", args.name),
            args.mode,
            args.dry_run,
        ),
        ArtifactsCommand::Restore(args) => trigger(
            api,
            Method::GET,
            "/api/artifacts/restore",
            &[],
            args.dry_run,
        ),
    }
}

fn files_command(api: &Api, command: FilesCommand) -> CliResult<Option<Value>> {
    match command {
        FilesCommand::List(args) => {
            let path = if args.whole {
                "/api/wholeFiles"
            } else {
                "/api/files"
            };
            json_read(api, path, &[])
        }
        FilesCommand::Get(args) => json_read(api, &format!("/api/wholeFile/{}", args.name), &[]),
        FilesCommand::Content(args) => text_read(
            api,
            &format!("/api/file/{}", args.name),
            &args.query.query,
            args.out,
        ),
        FilesCommand::Share(args) => text_read(
            api,
            &share_path(ShareResource::File, &args.name, None),
            &args.query.query,
            args.out,
        ),
        FilesCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/files",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        FilesCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            &format!("/api/file/{}", args.name),
            &[],
            &args.body_file,
            args.dry_run,
        ),
        FilesCommand::Replace(args) => json_body(
            api,
            Method::PUT,
            "/api/files",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        FilesCommand::Delete(args) => delete_resource(
            api,
            &format!("/api/file/{}", args.name),
            args.mode,
            args.dry_run,
        ),
    }
}

fn modules_command(api: &Api, command: ModulesCommand) -> CliResult<Option<Value>> {
    match command {
        ModulesCommand::List => json_read(api, "/api/modules", &[]),
        ModulesCommand::Get(args) => json_read(api, &format!("/api/module/{}", args.name), &[]),
        ModulesCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/modules",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ModulesCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            &format!("/api/module/{}", args.name),
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ModulesCommand::Replace(args) => json_body(
            api,
            Method::PUT,
            "/api/modules",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ModulesCommand::Delete(args) => delete_resource(
            api,
            &format!("/api/module/{}", args.name),
            args.mode,
            args.dry_run,
        ),
    }
}

fn settings_command(api: &Api, command: SettingsCommand) -> CliResult<Option<Value>> {
    match command {
        SettingsCommand::Get => {
            let data = api.request_json(Method::GET, "/api/settings", &[], None)?;
            Ok(Some(success_value(redact_sensitive_json(data))))
        }
        SettingsCommand::Update(args) => json_body(
            api,
            Method::PATCH,
            "/api/settings",
            &[],
            &args.body_file,
            args.dry_run,
        ),
    }
}

fn tokens_command(api: &Api, command: TokensCommand) -> CliResult<Option<Value>> {
    match command {
        TokensCommand::List(args) => {
            let mut query = Vec::new();
            if let Some(token_type) = args.token_type {
                query.push(("type".to_string(), token_type.to_string()));
            }
            if let Some(name) = args.name {
                query.push(("name".to_string(), name));
            }
            json_read(api, "/api/tokens", &query)
        }
        TokensCommand::Create(args) => json_body(
            api,
            Method::POST,
            "/api/token",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        TokensCommand::Delete(args) => {
            let query = vec![
                ("type".to_string(), args.token_type.to_string()),
                ("name".to_string(), args.name),
                ("mode".to_string(), args.mode.to_string()),
            ];
            trigger(
                api,
                Method::DELETE,
                &format!("/api/token/{}", args.token),
                &query,
                args.dry_run,
            )
        }
    }
}

fn archives_command(api: &Api, command: ArchivesCommand) -> CliResult<Option<Value>> {
    match command {
        ArchivesCommand::List => json_read(api, "/api/archives", &[]),
        ArchivesCommand::Get(args) => json_read(api, &format!("/api/archives/{}", args.id), &[]),
        ArchivesCommand::Delete(args) => trigger(
            api,
            Method::DELETE,
            &format!("/api/archives/{}", args.id),
            &[],
            args.dry_run,
        ),
        ArchivesCommand::Restore(args) => trigger(
            api,
            Method::POST,
            &format!("/api/archives/{}/restore", args.id),
            &[],
            args.dry_run,
        ),
    }
}

fn sync_command(api: &Api, command: SyncCommand) -> CliResult<Option<Value>> {
    match command {
        SyncCommand::Artifacts(args) => {
            trigger(api, Method::GET, "/api/sync/artifacts", &[], args.dry_run)
        }
        SyncCommand::Artifact(args) => trigger(
            api,
            Method::GET,
            &format!("/api/sync/artifact/{}", args.name),
            &[],
            args.dry_run,
        ),
    }
}

fn sort_command(api: &Api, command: SortCommand) -> CliResult<Option<Value>> {
    match command {
        SortCommand::Subs(args) => json_body(
            api,
            Method::POST,
            "/api/sort/subs",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SortCommand::Collections(args) => json_body(
            api,
            Method::POST,
            "/api/sort/collections",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SortCommand::Artifacts(args) => json_body(
            api,
            Method::POST,
            "/api/sort/artifacts",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SortCommand::Files(args) => json_body(
            api,
            Method::POST,
            "/api/sort/files",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SortCommand::Tokens(args) => json_body(
            api,
            Method::POST,
            "/api/sort/tokens",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        SortCommand::Archives(args) => json_body(
            api,
            Method::POST,
            "/api/sort/archives",
            &[],
            &args.body_file,
            args.dry_run,
        ),
    }
}

fn preview_command(api: &Api, command: PreviewCommand) -> CliResult<Option<Value>> {
    match command {
        PreviewCommand::Sub(args) => preview_with(api, "/api/preview/sub", args),
        PreviewCommand::Collection(args) => preview_with(api, "/api/preview/collection", args),
        PreviewCommand::File(args) => preview_with(api, "/api/preview/file", args),
    }
}

fn preview_with(api: &Api, path: &str, args: PreviewArgs) -> CliResult<Option<Value>> {
    let body = read_json_file(&args.body_file)?;
    let mut query = Vec::new();
    if let Some(target) = args.target {
        query.push(("target".to_string(), target));
    }
    json_value(api, Method::POST, path, &query, body, args.dry_run)
}

fn parse_command(api: &Api, command: ParseCommand) -> CliResult<Option<Value>> {
    match command {
        ParseCommand::Proxy(args) => json_body(
            api,
            Method::POST,
            "/api/proxy/parse",
            &[],
            &args.body_file,
            args.dry_run,
        ),
        ParseCommand::Rule(args) => json_body(
            api,
            Method::POST,
            "/api/rule/parse",
            &[],
            &args.body_file,
            args.dry_run,
        ),
    }
}

fn utils_command(api: &Api, command: UtilsCommand) -> CliResult<Option<Value>> {
    match command {
        UtilsCommand::Env => json_read(api, "/api/utils/env", &[]),
        UtilsCommand::Backup(args) => {
            let mut query = Vec::new();
            if let Some(action) = args.action {
                query.push(("action".to_string(), action.to_string()));
            }
            if let Some(keep) = args.keep {
                query.push(("keep".to_string(), keep));
            }
            if let Some(encode) = args.encode {
                query.push(("encode".to_string(), encode.to_string()));
            }
            trigger(api, Method::GET, "/api/utils/backup", &query, args.dry_run)
        }
        UtilsCommand::Refresh(args) => {
            trigger(api, Method::GET, "/api/utils/refresh", &[], args.dry_run)
        }
        UtilsCommand::NodeInfo(args) => {
            let body = read_json_file(&args.body_file)?;
            let mut query = Vec::new();
            if let Some(lang) = args.lang {
                query.push(("lang".to_string(), lang));
            }
            json_value(
                api,
                Method::POST,
                "/api/utils/node-info",
                &query,
                body,
                args.dry_run,
            )
        }
    }
}

fn storage_command(api: &Api, command: StorageCommand) -> CliResult<Option<Value>> {
    match command {
        StorageCommand::Export(args) => {
            let data = api.request_json(Method::GET, "/api/storage", &[], None)?;
            if let Some(path) = args.out {
                write_json_file(&path, &data)?;
                Ok(Some(success_value(json!({
                    "path": path,
                    "bytes": file_size(&path)?,
                }))))
            } else {
                Ok(Some(success_value(data)))
            }
        }
        StorageCommand::Restore(args) => json_body(
            api,
            Method::POST,
            "/api/storage",
            &[],
            &args.body_file,
            args.dry_run,
        ),
    }
}

fn request_command(api: &Api, args: RequestArgs) -> CliResult<Option<Value>> {
    let method = Method::from_bytes(args.method.as_bytes())
        .map_err(|err| CliError::input(format!("invalid HTTP method: {err}")))?;
    let body = match args.body_file {
        Some(path) => Some(read_json_file(&path)?),
        None => None,
    };

    if args.dry_run {
        return Ok(Some(success_value(dry_run_value(
            method.as_str(),
            api.url_for(&args.path),
            &args.query.query,
            body,
            true,
        ))));
    }

    let mut request = api.client.request(method.clone(), api.url_for(&args.path));
    if !args.query.query.is_empty() {
        request = request.query(&args.query.query);
    }
    if let Some(ref body) = body {
        request = request.json(body);
    }

    let response = request
        .send()
        .map_err(|err| CliError::network(format!("request failed: {err}")))?;

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();

    if content_type.contains("json") {
        let data = handle_json_response(response)?;
        Ok(Some(success_value(data)))
    } else {
        let text = handle_text_response(response)?;
        if let Some(path) = args.out {
            write_text_file(&path, &text)?;
            Ok(Some(success_value(json!({
                "path": path,
                "bytes": file_size(&path)?,
            }))))
        } else if api.json_output {
            Ok(Some(success_value(json!({ "content": text }))))
        } else {
            print_text(&text);
            Ok(None)
        }
    }
}

fn doctor_command(api: &Api, base: &ResolvedBaseUrl) -> CliResult<Option<Value>> {
    let env_info = api.request_json(Method::GET, "/api/utils/env", &[], None)?;
    let backend = env_info
        .get("backend")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let version = env_info
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let feature = env_info
        .get("feature")
        .cloned()
        .unwrap_or_else(|| json!({}));

    Ok(Some(success_value(json!({
        "base_url": base.value,
        "base_url_source": base.source,
        "config_path": base.config_path,
        "auth": {
            "required": false,
            "source": "not_required"
        },
        "reachable": true,
        "server": {
            "backend": backend,
            "version": version,
            "feature": feature,
        }
    }))))
}

fn resolve_command(command: ResolveCommand) -> CliResult<Option<Value>> {
    match command {
        ResolveCommand::Url(args) => resolve_url(&args.url),
    }
}

fn resolve_url(input: &str) -> CliResult<Option<Value>> {
    let url = Url::parse(input).map_err(|err| CliError::input(format!("invalid URL: {err}")))?;
    let segments: Vec<_> = url
        .path_segments()
        .map(|parts| parts.filter(|part| !part.is_empty()).collect())
        .unwrap_or_else(Vec::new);

    let share_index = segments.iter().position(|segment| *segment == "share");
    let download_index = segments.iter().position(|segment| *segment == "download");

    let resolved = if let Some(index) = share_index {
        resolve_share_segments(&segments[index..], &url)?
    } else if let Some(index) = download_index {
        resolve_download_segments(&segments[index..], &url)?
    } else {
        return Err(CliError::input(
            "unsupported Sub-Store URL shape".to_string(),
        ));
    };

    Ok(Some(success_value(resolved)))
}

fn resolve_share_segments(segments: &[&str], url: &Url) -> CliResult<Value> {
    let share_type = *segments
        .get(1)
        .ok_or_else(|| CliError::input("missing share resource type".to_string()))?;
    let name = *segments
        .get(2)
        .ok_or_else(|| CliError::input("missing resource name".to_string()))?;
    let target = segments.get(3).copied();

    let resource = match share_type {
        "sub" => "subscription",
        "col" => "collection",
        "file" => "file",
        other => {
            return Err(CliError::input(format!(
                "unsupported share resource type: {other}"
            )));
        }
    };

    Ok(json!({
        "kind": "share",
        "resource": resource,
        "name": name,
        "target": target,
        "token": url.query_pairs().find(|(key, _)| key == "token").map(|(_, value)| value.to_string()),
        "url": url.as_str(),
    }))
}

fn resolve_download_segments(segments: &[&str], url: &Url) -> CliResult<Value> {
    if segments.len() < 2 {
        return Err(CliError::input(
            "missing download resource name".to_string(),
        ));
    }

    let (resource, name_index) = if segments.get(1) == Some(&"collection") {
        ("collection", 2)
    } else {
        ("subscription", 1)
    };

    let name = *segments
        .get(name_index)
        .ok_or_else(|| CliError::input("missing download resource name".to_string()))?;
    let next = segments.get(name_index + 1).copied();
    let target = next.filter(|segment| *segment != "api");
    let extra_path = if next == Some("api") {
        segments[(name_index + 1)..].join("/")
    } else if segments.len() > name_index + 2 {
        segments[(name_index + 2)..].join("/")
    } else {
        String::new()
    };

    Ok(json!({
        "kind": "download",
        "resource": resource,
        "name": name,
        "target": target,
        "extra_path": if extra_path.is_empty() { Value::Null } else { Value::String(extra_path) },
        "url": url.as_str(),
    }))
}

fn init_command(args: InitArgs, json_output: bool) -> CliResult<Option<Value>> {
    let config_path = config_path()?;
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            CliError::io(format!(
                "failed to create config directory {}: {err}",
                parent.display()
            ))
        })?;
    }

    let config = Config {
        base_url: Some(args.base_url),
    };
    let serialized = toml::to_string_pretty(&config)
        .map_err(|err| CliError::parse(format!("failed to serialize config: {err}")))?;
    fs::write(&config_path, serialized).map_err(|err| {
        CliError::io(format!(
            "failed to write config {}: {err}",
            config_path.display()
        ))
    })?;

    if json_output {
        Ok(Some(success_value(json!({
            "config_path": config_path,
            "base_url": config.base_url,
        }))))
    } else {
        println!("wrote {}", config_path.display());
        Ok(None)
    }
}

fn load_config() -> CliResult<Config> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(Config::default());
    }

    let content = fs::read_to_string(&path)
        .map_err(|err| CliError::io(format!("failed to read config {}: {err}", path.display())))?;
    toml::from_str(&content)
        .map_err(|err| CliError::parse(format!("failed to parse config {}: {err}", path.display())))
}

fn resolve_base_url(flag: Option<&str>, config: &Config) -> ResolvedBaseUrl {
    let config_path = config_path()
        .unwrap_or_else(|_| PathBuf::from(format!("~/{CONFIG_DIR_NAME}/{CONFIG_FILE_NAME}")));

    if let Some(value) = flag {
        return ResolvedBaseUrl {
            value: value.to_string(),
            source: "flag",
            config_path,
        };
    }

    if let Ok(value) = std::env::var("SUBSTORE_BASE_URL") {
        if !value.trim().is_empty() {
            return ResolvedBaseUrl {
                value,
                source: "env",
                config_path,
            };
        }
    }

    if let Some(value) = config.base_url.clone() {
        return ResolvedBaseUrl {
            value,
            source: "config",
            config_path,
        };
    }

    ResolvedBaseUrl {
        value: DEFAULT_BASE_URL.to_string(),
        source: "default",
        config_path,
    }
}

fn config_path() -> CliResult<PathBuf> {
    let home = dirs::home_dir()
        .ok_or_else(|| CliError::config("could not determine home directory".to_string()))?;
    Ok(home.join(CONFIG_DIR_NAME).join(CONFIG_FILE_NAME))
}

fn json_read(api: &Api, path: &str, query: &[(String, String)]) -> CliResult<Option<Value>> {
    let data = api.request_json(Method::GET, path, query, None)?;
    Ok(Some(success_value(data)))
}

fn json_body(
    api: &Api,
    method: Method,
    path: &str,
    query: &[(String, String)],
    body_file: &Path,
    dry_run: bool,
) -> CliResult<Option<Value>> {
    let body = read_json_file(body_file)?;
    json_value(api, method, path, query, body, dry_run)
}

fn json_value(
    api: &Api,
    method: Method,
    path: &str,
    query: &[(String, String)],
    body: Value,
    dry_run: bool,
) -> CliResult<Option<Value>> {
    if dry_run {
        Ok(Some(success_value(dry_run_value(
            method.as_str(),
            path.to_string(),
            query,
            Some(body),
            false,
        ))))
    } else {
        let data = api.request_json(method, path, query, Some(&body))?;
        Ok(Some(success_value(data)))
    }
}

fn trigger(
    api: &Api,
    method: Method,
    path: &str,
    query: &[(String, String)],
    dry_run: bool,
) -> CliResult<Option<Value>> {
    if dry_run {
        Ok(Some(success_value(dry_run_value(
            method.as_str(),
            path.to_string(),
            query,
            None,
            false,
        ))))
    } else {
        let data = api.request_json(method, path, query, None)?;
        Ok(Some(success_value(data)))
    }
}

fn delete_resource(
    api: &Api,
    path: &str,
    mode: DeleteMode,
    dry_run: bool,
) -> CliResult<Option<Value>> {
    let query = vec![("mode".to_string(), mode.to_string())];
    trigger(api, Method::DELETE, path, &query, dry_run)
}

fn text_read(
    api: &Api,
    path: &str,
    query: &[(String, String)],
    out: Option<PathBuf>,
) -> CliResult<Option<Value>> {
    let text = api.request_text(Method::GET, path, query)?;

    if let Some(path) = out {
        write_text_file(&path, &text)?;
        Ok(Some(success_value(json!({
            "path": path,
            "bytes": file_size(&path)?,
        }))))
    } else if api.json_output {
        Ok(Some(success_value(json!({ "content": text }))))
    } else {
        print_text(&text);
        Ok(None)
    }
}

fn dry_run_value(
    method: &str,
    path_or_url: String,
    query: &[(String, String)],
    body: Option<Value>,
    url: bool,
) -> Value {
    let mut value = if url {
        json!({
            "dry_run": true,
            "method": method,
            "url": path_or_url,
            "query": map_from_pairs(query),
        })
    } else {
        json!({
            "dry_run": true,
            "method": method,
            "path": path_or_url,
            "query": map_from_pairs(query),
        })
    };

    if let Some(body) = body {
        value["body"] = body;
    }

    value
}

fn read_json_file(path: &Path) -> CliResult<Value> {
    let content = fs::read_to_string(path)
        .map_err(|err| CliError::io(format!("failed to read {}: {err}", path.display())))?;
    serde_json::from_str(&content)
        .map_err(|err| CliError::parse(format!("failed to parse JSON {}: {err}", path.display())))
}

fn write_json_file(path: &Path, value: &Value) -> CliResult<()> {
    let content = serde_json::to_string_pretty(value)
        .map_err(|err| CliError::parse(format!("failed to serialize JSON: {err}")))?;
    write_text_file(path, &format!("{content}\n"))
}

fn write_text_file(path: &Path, content: &str) -> CliResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|err| {
                CliError::io(format!(
                    "failed to create directory {}: {err}",
                    parent.display()
                ))
            })?;
        }
    }

    fs::write(path, content)
        .map_err(|err| CliError::io(format!("failed to write {}: {err}", path.display())))
}

fn file_size(path: &Path) -> CliResult<u64> {
    fs::metadata(path)
        .map_err(|err| CliError::io(format!("failed to stat {}: {err}", path.display())))
        .map(|meta| meta.len())
}

fn handle_json_response(response: Response) -> CliResult<Value> {
    let status = response.status();
    let body: Value = response
        .json()
        .map_err(|err| CliError::parse(format!("failed to parse JSON response: {err}")))?;

    if !status.is_success() {
        return Err(api_error_from_body(status.as_u16(), body));
    }

    match body.get("status").and_then(Value::as_str) {
        Some("success") => Ok(body.get("data").cloned().unwrap_or(Value::Null)),
        Some("failed") => Err(api_error_from_body(status.as_u16(), body)),
        _ => Ok(body),
    }
}

fn handle_text_response(response: Response) -> CliResult<String> {
    let status = response.status();
    let text = response
        .text()
        .map_err(|err| CliError::parse(format!("failed to read response body: {err}")))?;

    if !status.is_success() {
        if let Ok(json) = serde_json::from_str::<Value>(&text) {
            Err(api_error_from_body(status.as_u16(), json))
        } else {
            Err(CliError::api(
                format!("request failed with HTTP {}", status.as_u16()),
                Some(status.as_u16()),
                None,
                Some(json!({ "body": text })),
            ))
        }
    } else {
        Ok(text)
    }
}

fn api_error_from_body(status: u16, body: Value) -> CliError {
    let code = body
        .get("error")
        .and_then(|error| error.get("code"))
        .and_then(|value| match value {
            Value::String(string) => Some(string.clone()),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        });
    let message = body
        .get("error")
        .and_then(|error| error.get("message"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("request failed with HTTP {status}"));
    let details = body
        .get("error")
        .and_then(|error| error.get("details"))
        .cloned();

    CliError::api(message, Some(status), code, details)
}

fn redact_sensitive_json(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut redacted = Map::new();
            for (key, value) in object {
                if is_sensitive_key(&key) {
                    redacted.insert(key, Value::String("[redacted]".to_string()));
                } else {
                    redacted.insert(key, redact_sensitive_json(value));
                }
            }
            Value::Object(redacted)
        }
        Value::Array(values) => {
            Value::Array(values.into_iter().map(redact_sensitive_json).collect())
        }
        other => other,
    }
}

fn is_sensitive_key(key: &str) -> bool {
    let lowered = key.to_ascii_lowercase();
    [
        "token",
        "password",
        "secret",
        "cookie",
        "authorization",
        "key",
    ]
    .iter()
    .any(|needle| lowered.contains(needle))
}

fn map_from_pairs(pairs: &[(String, String)]) -> Value {
    let mut object = Map::new();
    for (key, value) in pairs {
        object.insert(key.clone(), Value::String(value.clone()));
    }
    Value::Object(object)
}

fn success_value(data: Value) -> Value {
    json!({
        "ok": true,
        "data": data,
    })
}

fn print_success(value: Value) {
    println!(
        "{}",
        serde_json::to_string_pretty(&value).expect("success output should serialize")
    );
}

fn print_error(err: CliError) {
    let payload = json!({
        "ok": false,
        "error": {
            "kind": err.kind.as_str(),
            "message": err.message,
            "status": err.status,
            "code": err.code,
            "details": err.details,
        }
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&payload).expect("error output should serialize")
    );
    std::process::exit(1);
}

fn print_text(text: &str) {
    print!("{text}");
}

#[derive(Clone, Copy)]
enum ShareResource {
    Sub,
    Collection,
    File,
}

fn share_path(resource: ShareResource, name: &str, target: Option<&str>) -> String {
    match resource {
        ShareResource::Sub => match target {
            Some(target) => format!("/share/sub/{name}/{target}"),
            None => format!("/share/sub/{name}"),
        },
        ShareResource::Collection => match target {
            Some(target) => format!("/share/col/{name}/{target}"),
            None => format!("/share/col/{name}"),
        },
        ShareResource::File => format!("/share/file/{name}"),
    }
}

fn download_path(collection: bool, name: &str, target: Option<&str>) -> String {
    if collection {
        match target {
            Some(target) => format!("/download/collection/{name}/{target}"),
            None => format!("/download/collection/{name}"),
        }
    } else {
        match target {
            Some(target) => format!("/download/{name}/{target}"),
            None => format!("/download/{name}"),
        }
    }
}

#[derive(Debug)]
struct CliError {
    kind: ErrorKind,
    message: String,
    status: Option<u16>,
    code: Option<String>,
    details: Option<Value>,
}

#[derive(Debug)]
enum ErrorKind {
    Api,
    Config,
    Input,
    Io,
    Network,
    Parse,
}

impl ErrorKind {
    fn as_str(&self) -> &'static str {
        match self {
            ErrorKind::Api => "api",
            ErrorKind::Config => "config",
            ErrorKind::Input => "input",
            ErrorKind::Io => "io",
            ErrorKind::Network => "network",
            ErrorKind::Parse => "parse",
        }
    }
}

type CliResult<T> = Result<T, CliError>;

impl CliError {
    fn api(
        message: String,
        status: Option<u16>,
        code: Option<String>,
        details: Option<Value>,
    ) -> Self {
        Self {
            kind: ErrorKind::Api,
            message,
            status,
            code,
            details,
        }
    }

    fn config(message: String) -> Self {
        Self {
            kind: ErrorKind::Config,
            message,
            status: None,
            code: None,
            details: None,
        }
    }

    fn input(message: String) -> Self {
        Self {
            kind: ErrorKind::Input,
            message,
            status: None,
            code: None,
            details: None,
        }
    }

    fn io(message: String) -> Self {
        Self {
            kind: ErrorKind::Io,
            message,
            status: None,
            code: None,
            details: None,
        }
    }

    fn network(message: String) -> Self {
        Self {
            kind: ErrorKind::Network,
            message,
            status: None,
            code: None,
            details: None,
        }
    }

    fn parse(message: String) -> Self {
        Self {
            kind: ErrorKind::Parse,
            message,
            status: None,
            code: None,
            details: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_share_url() {
        let value = resolve_url("https://example.com/share/sub/demo/ClashMeta?token=abc")
            .unwrap()
            .unwrap();
        assert_eq!(value["data"]["kind"], "share");
        assert_eq!(value["data"]["resource"], "subscription");
        assert_eq!(value["data"]["name"], "demo");
        assert_eq!(value["data"]["target"], "ClashMeta");
        assert_eq!(value["data"]["token"], "abc");
    }

    #[test]
    fn resolve_download_monitor_url() {
        let value = resolve_url("https://example.com/download/demo/api/v1/server/details")
            .unwrap()
            .unwrap();
        assert_eq!(value["data"]["kind"], "download");
        assert_eq!(value["data"]["resource"], "subscription");
        assert_eq!(value["data"]["name"], "demo");
        assert_eq!(value["data"]["target"], Value::Null);
        assert_eq!(value["data"]["extra_path"], "api/v1/server/details");
    }

    #[test]
    fn redacts_sensitive_keys() {
        let value = json!({
            "gistToken": "secret",
            "nested": { "password": "value" },
            "normal": "keep"
        });
        let redacted = redact_sensitive_json(value);
        assert_eq!(redacted["gistToken"], "[redacted]");
        assert_eq!(redacted["nested"]["password"], "[redacted]");
        assert_eq!(redacted["normal"], "keep");
    }

    #[test]
    fn parses_key_value_pairs() {
        let pair = parse_key_val("token=abc").unwrap();
        assert_eq!(pair.0, "token");
        assert_eq!(pair.1, "abc");
    }
}
