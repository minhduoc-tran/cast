//! The API words completion offers for each framework, besides its language's own.

pub(super) const REACT: &[&str] = &[
    "useState", "useEffect", "useMemo", "useCallback", "useRef", "useContext", "useReducer", "useLayoutEffect",
    "useId", "useTransition", "useDeferredValue", "createContext", "forwardRef", "memo", "lazy", "Suspense",
    "Fragment", "StrictMode", "createRoot", "render", "props", "children", "className", "onClick", "onChange",
    "onSubmit", "htmlFor", "key", "ref", "style", "dangerouslySetInnerHTML", "ReactNode", "FC", "PropsWithChildren",
];

pub(super) const NEXT_JS: &[&str] = &[
    "useRouter", "usePathname", "useSearchParams", "useParams", "redirect", "notFound", "Link", "Image", "Script",
    "Head", "Metadata", "generateMetadata", "generateStaticParams", "getServerSideProps", "getStaticProps",
    "getStaticPaths", "NextRequest", "NextResponse", "revalidatePath", "revalidateTag", "cookies", "headers",
    "useState", "useEffect", "useMemo", "useCallback", "useRef", "className", "children", "params", "searchParams",
];

pub(super) const VUE: &[&str] = &[
    "template", "script", "setup", "style", "scoped", "ref", "reactive", "computed", "watch", "watchEffect",
    "onMounted", "onUnmounted", "onBeforeMount", "onUpdated", "nextTick", "defineProps", "defineEmits",
    "defineExpose", "defineModel", "withDefaults", "provide", "inject", "toRefs", "v-if", "v-else", "v-else-if",
    "v-for", "v-model", "v-show", "v-bind", "v-on", "v-slot", "slot", "emit", "props", "router-link",
    "router-view", "useRoute", "useRouter",
];

pub(super) const SVELTE: &[&str] = &[
    "script", "style", "export", "onMount", "onDestroy", "beforeUpdate", "afterUpdate", "tick", "writable",
    "readable", "derived", "createEventDispatcher", "setContext", "getContext", "each", "await", "then", "bind",
    "transition", "slot",
];

pub(super) const ANGULAR: &[&str] = &[
    "Component", "Injectable", "NgModule", "Input", "Output", "EventEmitter", "OnInit", "OnDestroy", "ngOnInit",
    "ngOnDestroy", "ngOnChanges", "ViewChild", "HostListener", "Directive", "Pipe", "PipeTransform",
    "HttpClient", "Observable", "Subject", "BehaviorSubject", "subscribe", "pipe", "map", "inject", "signal",
    "computed", "effect", "selector", "templateUrl", "styleUrls", "standalone", "imports", "providers",
    "constructor", "Router", "ActivatedRoute", "FormGroup", "FormControl", "Validators",
];

pub(super) const EXPRESS: &[&str] = &[
    "express", "require", "app", "router", "Router", "get", "post", "put", "patch", "delete", "use", "listen",
    "req", "res", "next", "params", "query", "body", "headers", "status", "json", "send", "redirect", "static",
    "urlencoded", "middleware", "cors", "process", "env",
];

pub(super) const NEST_JS: &[&str] = &[
    "Module", "Controller", "Injectable", "Get", "Post", "Put", "Patch", "Delete", "Body", "Param", "Query",
    "Headers", "Req", "Res", "UseGuards", "UseInterceptors", "UsePipes", "CanActivate", "ExecutionContext",
    "HttpException", "HttpStatus", "NotFoundException", "BadRequestException", "Inject", "InjectRepository",
    "Repository", "ConfigService", "imports", "controllers", "providers", "exports", "constructor",
];

pub(super) const DJANGO: &[&str] = &[
    "models", "Model", "CharField", "TextField", "IntegerField", "BooleanField", "DateTimeField", "ForeignKey",
    "ManyToManyField", "OneToOneField", "on_delete", "CASCADE", "max_length", "auto_now_add", "objects",
    "filter", "exclude", "get", "create", "all", "order_by", "values", "annotate", "aggregate", "Meta",
    "render", "redirect", "get_object_or_404", "HttpResponse", "JsonResponse", "path", "include", "urlpatterns",
    "views", "View", "ListView", "DetailView", "forms", "Form", "ModelForm", "admin", "register", "settings",
    "request", "login_required", "serializers", "ModelSerializer",
];

pub(super) const FLASK: &[&str] = &[
    "Flask", "app", "route", "methods", "request", "jsonify", "render_template", "redirect", "url_for",
    "session", "abort", "flash", "Blueprint", "register_blueprint", "before_request", "after_request",
    "errorhandler", "make_response", "send_file", "run", "debug", "args", "form", "json", "config",
];

pub(super) const FAST_API: &[&str] = &[
    "FastAPI", "APIRouter", "app", "router", "get", "post", "put", "patch", "delete", "Depends", "HTTPException",
    "status_code", "Query", "Path", "Body", "Header", "Cookie", "Form", "File", "UploadFile", "Request",
    "Response", "JSONResponse", "BaseModel", "Field", "response_model", "include_router", "middleware",
    "BackgroundTasks", "async", "await", "uvicorn",
];

pub(super) const LARAVEL: &[&str] = &[
    "Route", "get", "post", "put", "patch", "delete", "middleware", "group", "name", "Controller", "Request",
    "Response", "Model", "Eloquent", "fillable", "guarded", "hasMany", "belongsTo", "belongsToMany", "hasOne",
    "where", "first", "firstOrFail", "find", "findOrFail", "create", "update", "paginate", "with", "validate",
    "view", "redirect", "response", "json", "auth", "Auth", "DB", "Schema", "Blueprint", "migration", "artisan",
    "env", "config", "Collection",
];

pub(super) const RAILS: &[&str] = &[
    "ApplicationController", "ApplicationRecord", "ActiveRecord", "has_many", "belongs_to", "has_one",
    "has_and_belongs_to_many", "validates", "presence", "uniqueness", "before_action", "after_action", "params",
    "permit", "require", "render", "redirect_to", "respond_to", "where", "find", "find_by", "create", "update",
    "destroy", "order", "includes", "joins", "scope", "resources", "resource", "routes", "migration",
    "add_column", "create_table", "references", "timestamps",
];

pub(super) const SPRING_BOOT: &[&str] = &[
    "SpringBootApplication", "RestController", "Controller", "Service", "Repository", "Component",
    "Configuration", "Bean", "Autowired", "Value", "RequestMapping", "GetMapping", "PostMapping", "PutMapping",
    "DeleteMapping", "PatchMapping", "PathVariable", "RequestParam", "RequestBody", "ResponseEntity",
    "HttpStatus", "Entity", "Table", "Id", "GeneratedValue", "Column", "OneToMany", "ManyToOne",
    "JpaRepository", "Transactional", "SpringApplication", "Optional", "List",
];

pub(super) const FLUTTER: &[&str] = &[
    "StatelessWidget", "StatefulWidget", "State", "Widget", "BuildContext", "build", "setState", "initState",
    "dispose", "MaterialApp", "Scaffold", "AppBar", "Text", "Container", "Column", "Row", "Center", "Padding",
    "SizedBox", "Expanded", "ListView", "ElevatedButton", "TextButton", "IconButton", "Icon", "Icons", "Image",
    "TextField", "GestureDetector", "Navigator", "MaterialPageRoute", "Theme", "Colors", "EdgeInsets",
    "MainAxisAlignment", "CrossAxisAlignment", "FutureBuilder", "StreamBuilder", "child", "children", "onPressed",
    "runApp", "const", "super",
];

pub(super) const SWIFT_UI: &[&str] = &[
    "View", "body", "some", "State", "Binding", "ObservedObject", "StateObject", "EnvironmentObject",
    "Environment", "Published", "ObservableObject", "Observable", "Text", "Image", "Button", "VStack", "HStack",
    "ZStack", "List", "ForEach", "NavigationStack", "NavigationLink", "Spacer", "Divider", "TextField", "Toggle",
    "Picker", "Sheet", "sheet", "padding", "frame", "font", "foregroundStyle", "background", "onAppear",
    "onTapGesture", "task", "Color", "App", "WindowGroup", "Scene", "Preview",
];
