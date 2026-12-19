//! Korean patch for the overlays (F10 menu): a table from the menu's English
//! text to Korean and a few patterns for texts put together at run time.
//! `text` measures, wraps and draws the Korean; Hangul comes from a Noto Sans
//! CJK KR subset. Text with no entry is drawn as it was (English), so new
//! texts of a later version keep working.
//!
//! Added by the Korean patch (apply_ko.py); not part of upstream VODKA.

use std::collections::HashMap;
use std::sync::OnceLock;

/// English (as the menu builds it) -> Korean.
static TABLE: &[(&str, &str)] = &[
    ("Off", "끔"),
    ("None", "없음"),
    ("Generating now", "지금 생성 중"),
    ("Ready now", "지금 사용 가능"),
    ("XeSS stays on until you restart the game. Auto then picks DLSS or FSR.", "XeSS는 게임을 다시 시작할 때까지 유지됩니다. 그 뒤에는 자동이 DLSS나 FSR을 고릅니다."),
    ("Restart required", "재시작 필요"),
    ("After a restart", "재시작 후"),
    ("Not running", "실행 안 됨"),
    ("With upscaling on", "업스케일링을 켜면"),
    ("Turn on DLSS, FSR or XeSS upscaling. Frame generation needs it.", "DLSS, FSR, XeSS 업스케일링을 켜세요. 프레임 생성에 필요합니다."),
    ("On RTX 40, 3x and 4x need Unlock frame generation in the launcher and a restart.", "RTX 40에서 3x, 4x는 런처의 Unlock frame generation과 재시작이 필요합니다."),
    ("Turn on DLSS, FSR or XeSS upscaling, then restart the game.", "DLSS, FSR, XeSS 업스케일링을 켠 뒤 게임을 다시 시작하세요."),
    ("Frame generation does not support this game build.", "이 게임 빌드는 프레임 생성을 지원하지 않습니다."),
    ("Not installed", "설치 안 됨"),
    ("NVIDIA only", "NVIDIA 전용"),
    ("Unavailable", "사용 불가"),
    ("Not in this session", "이번 실행에서는 없음"),
    ("Active", "사용 중"),
    ("Runs", "실행"),
    ("Key bound.", "키를 지정했습니다."),
    ("Binding cleared.", "키 지정을 해제했습니다."),
    ("Mouse and keyboard reset.", "마우스와 키보드를 초기화했습니다."),
    ("Could not save settings.ini. Check file access and try again.", "settings.ini를 저장하지 못했습니다. 파일 권한을 확인하고 다시 시도하세요."),
    ("Default", "기본값"),
    ("The [ and ] keys also change this while you play.", "게임 중에 [ 와 ] 키로도 바꿀 수 있습니다."),
    ("Weapon wheel sensitivity", "무기 휠 감도"),
    ("Mouse speed in the weapon wheel and while the mouse moves the right stick.", "무기 휠에서, 그리고 마우스로 오른쪽 스틱을 움직일 때의 마우스 속도."),
    ("Invert Y axis", "Y축 반전"),
    ("Moving the mouse up looks down.", "마우스를 위로 움직이면 아래를 봅니다."),
    ("Scroll wheel switches weapons", "마우스 휠로 무기 전환"),
    ("Also changes items inside the weapon wheel. Requires Extra PC keys.", "무기 휠 안의 항목도 바꿉니다. PC 추가 키가 필요합니다."),
    ("Sprint input", "달리기 입력"),
    ("How the optional Auto-sprint key works while you move. Match your controller layout in the game.", "이동 중 자동 달리기 키의 동작 방식. 게임의 컨트롤러 배치에 맞추세요."),
    ("Tap", "연타"),
    ("Hold A", "A 누르고 있기"),
    ("Click", "클릭"),
    ("Hold", "누르고 있기"),
    ("Extra PC keys", "PC 추가 키"),
    ("Separate keys for actions that share one controller button, such as headlights, diving and quick throw.", "전조등, 잠수, 빠른 투척처럼 컨트롤러 버튼 하나를 같이 쓰는 동작에 따로 키를 줍니다."),
    ("Match controller layout", "컨트롤러 배치 맞추기"),
    ("Keeps on-foot controls in step with the controller layout chosen in the game.", "도보 조작을 게임에서 고른 컨트롤러 배치에 맞춥니다."),
    ("Button icons", "버튼 아이콘"),
    ("Which button icons the game shows.", "게임에 표시할 버튼 아이콘."),
    ("Auto", "자동"),
    ("Keys", "키보드"),
    ("Keyboard vehicle controls", "키보드 차량 조작"),
    ("PC-style controls for driving and flying. Press F5 to temporarily use on-foot controls.", "운전과 비행을 PC식으로 조작합니다. F5로 잠시 도보 조작을 쓸 수 있습니다."),
    ("Camera auto-center", "카메라 자동 정렬"),
    ("When the vehicle camera moves back behind you. Auto waits 1.5 seconds after you move the mouse. \
             Once active, press F8 to switch modes.", "차량 카메라가 뒤로 돌아오는 시점. 자동은 마우스를 움직인 뒤 1.5초 기다립니다. 켜진 뒤에는 F8로 모드를 바꿉니다."),
    ("Original", "원래대로"),
    ("Key binding", "키 지정"),
    ("This action is unavailable.", "이 동작은 사용할 수 없습니다."),
    ("Reset mouse and keyboard", "마우스·키보드 초기화"),
    ("Restores every mouse and keyboard setting and every key binding.", "마우스·키보드 설정과 키 지정을 모두 되돌립니다."),
    ("Move forward", "앞으로 이동"),
    ("Also accelerates with keyboard vehicle controls.", "키보드 차량 조작에서는 가속도 합니다."),
    ("Move backward", "뒤로 이동"),
    ("Also brakes with keyboard vehicle controls.", "키보드 차량 조작에서는 브레이크도 합니다."),
    ("Move left", "왼쪽 이동"),
    ("Also steers.", "조향도 합니다."),
    ("Move right", "오른쪽 이동"),
    ("Sprint", "달리기"),
    ("Auto-sprint", "자동 달리기"),
    ("Hold while moving to use the selected sprint input.", "이동 중 누르고 있으면 고른 달리기 입력을 씁니다."),
    ("Sprint / Confirm", "달리기 / 확인"),
    ("Jump / Climb", "점프 / 오르기"),
    ("Crouch", "웅크리기"),
    ("Look behind", "뒤돌아보기"),
    ("Dive", "잠수"),
    ("Dive underwater", "물속으로 잠수"),
    ("Requires Extra PC keys.", "PC 추가 키가 필요합니다."),
    ("Fire", "사격"),
    ("Aim", "조준"),
    ("Reload / Cancel", "재장전 / 취소"),
    ("Weapon wheel", "무기 휠"),
    ("Hold it, then pick with the mouse.", "누른 채 마우스로 고릅니다."),
    ("Take cover", "엄폐"),
    ("Also fires from a car.", "차 안에서는 사격도 합니다."),
    ("Quick throw / Detonate", "빠른 투척 / 기폭"),
    ("Switch shoulder", "어깨 전환"),
    ("While aiming on foot. Requires Extra PC keys.", "도보 조준 중에. PC 추가 키가 필요합니다."),
    ("Focus", "집중"),
    ("Special ability", "특수 능력"),
    ("Press both sticks at once with one key.", "키 하나로 두 스틱을 동시에 누릅니다."),
    ("Enter / Exit vehicle", "차량 타기 / 내리기"),
    ("Handbrake", "핸드브레이크"),
    ("For land vehicles with keyboard vehicle controls.", "키보드 차량 조작의 지상 차량용."),
    ("Horn", "경적"),
    ("Headlights", "전조등"),
    ("Aim from vehicle", "차량에서 조준"),
    ("Turn left", "왼쪽 회전"),
    ("Turn right", "오른쪽 회전"),
    ("Pitch forward", "기수 내리기"),
    ("Lower the nose. Bind both pitch directions to use them.", "기수를 내립니다. 위아래 둘 다 지정해야 씁니다."),
    ("Pitch back", "기수 올리기"),
    ("Raise the nose. Bind both pitch directions to use them.", "기수를 올립니다. 위아래 둘 다 지정해야 씁니다."),
    ("Landing gear", "랜딩 기어"),
    ("Takes priority over quick throw while flying.", "비행 중에는 빠른 투척보다 우선합니다."),
    ("Interact", "상호작용"),
    ("Phone", "휴대폰"),
    ("D-pad left", "방향키 왼쪽"),
    ("Also moves left in menus.", "메뉴에서는 왼쪽 이동도 합니다."),
    ("Map", "지도"),
    ("Pause menu", "일시정지 메뉴"),
    ("Quick navigation", "빠른 탐색"),
    ("Hold it and press the Jump / Climb key to change the camera.", "누른 채 점프 / 오르기 키를 누르면 카메라가 바뀝니다."),
    ("Mouse as right stick", "마우스로 오른쪽 스틱"),
    ("Hold to move the right stick with the mouse.", "누르고 있으면 마우스로 오른쪽 스틱을 움직입니다."),
    ("Right stick up", "오른쪽 스틱 위"),
    ("Right stick down", "오른쪽 스틱 아래"),
    ("Right stick left", "오른쪽 스틱 왼쪽"),
    ("Right stick right", "오른쪽 스틱 오른쪽"),
    ("Press a key", "키를 누르세요"),
    ("Reset", "초기화"),
    ("(unbound)", "(지정 안 됨)"),
    ("On", "켬"),
    ("Keyboard and mouse controls are off.", "키보드·마우스 조작이 꺼져 있습니다."),
    ("The environment fixes this value.", "환경 변수가 이 값을 고정합니다."),
    ("Could not save the change to bindings.ini.", "bindings.ini에 저장하지 못했습니다."),
    ("Cancel", "취소"),
    ("Delete", "Delete"),
    ("Clear", "해제"),
    ("Hide", "숨김"),
    ("Move", "이동"),
    ("Change", "변경"),
    ("Next tab", "다음 탭"),
    ("Game", "게임"),
    ("Environment", "환경 변수"),
    ("Next start", "다음 실행"),
    ("Press again to reset", "한 번 더 누르면 초기화"),
    ("Now", "즉시"),
    ("Now, the picture resets once", "즉시 (화면이 한 번 리셋됨)"),
    ("Applies", "적용"),
    ("Press a key or Mouse1 to Mouse5.", "키나 Mouse1~Mouse5를 누르세요."),
    ("This game build cannot apply this setting.", "이 게임 빌드에는 이 설정을 적용할 수 없습니다."),
    ("Frame generation is not running.", "프레임 생성이 실행 중이 아닙니다."),
    ("Graphics", "그래픽"),
    ("Display", "디스플레이"),
    ("Key bindings", "키 지정"),
    ("Advanced", "고급"),
    ("Engine overrides", "엔진 설정 덮어쓰기"),
    ("Console settings that were never tested on PC. Some do nothing, and some can break the picture.", "PC에서 검증되지 않은 콘솔 설정입니다. 효과가 없거나 화면이 깨질 수 있습니다."),
    ("Mouse", "마우스"),
    ("Keyboard", "키보드"),
    ("Driving", "운전"),
    ("On foot", "도보"),
    ("Combat", "전투"),
    ("Vehicles", "차량"),
    ("Aircraft", "항공기"),
    ("Phone and menus", "휴대폰과 메뉴"),
    ("Minigames", "미니게임"),
    ("Defaults", "기본값"),
    ("Image quality", "화질"),
    ("Upscaling", "업스케일링"),
    ("Rebuilds a sharp image from fewer pixels. TAAU is the game's own upscaler. DLSS needs an RTX GPU.", "적은 픽셀로 선명한 화면을 만듭니다. TAAU는 게임 자체 업스케일러, DLSS는 RTX GPU가 필요합니다."),
    ("Upscaling mode", "업스케일링 모드"),
    ("Lower modes render fewer pixels for more FPS. Native renders at full resolution.", "낮은 모드일수록 적은 픽셀로 그려 FPS가 오릅니다. 네이티브는 원래 해상도로 그립니다."),
    ("Sharpness", "선명도"),
    ("Raise it for crisper detail. Too high adds bright halos around edges.", "올리면 디테일이 또렷해집니다. 너무 높으면 경계에 밝은 테두리가 생깁니다."),
    ("Sharpening filter", "선명화 필터"),
    ("RCAS and NIS work with DLSS and FSR. CAS needs DLSS.", "RCAS와 NIS는 DLSS·FSR과 함께 쓰고, CAS는 DLSS가 필요합니다."),
    ("Uses DLSS to clean up noise in ray-traced reflections and shadows. Uses more VRAM.", "DLSS로 레이 트레이싱 반사와 그림자의 노이즈를 정리합니다. VRAM을 더 씁니다."),
    ("Smoothness and response", "부드러움과 반응"),
    ("Adds frames for smoother motion. Needs DLSS, FSR or XeSS upscaling. It adds input delay, so turn it on \
             when the game already runs at 40 FPS or more.", "프레임을 추가해 움직임을 부드럽게 합니다. DLSS, FSR, XeSS 업스케일링이 필요하고 입력 지연이 늘어나므로 40 FPS 이상일 때 켜세요."),
    ("Frame generation type", "프레임 생성 방식"),
    ("DLSS works on RTX 40 and 50. On RTX 20 and 30 it needs Unlock frame generation or DLSS INT8 in the \
             launcher. FSR and XeSS give 2x on NVIDIA and AMD GPUs. XeSS applies after a restart.", "DLSS는 RTX 40·50에서 동작합니다. RTX 20·30은 런처의 Unlock frame generation이나 DLSS INT8이 필요합니다. FSR·XeSS는 NVIDIA·AMD에서 2x, XeSS는 재시작 후 적용됩니다."),
    ("Makes the game react faster to your input. Boost also keeps the GPU clock high, which uses more power.", "입력 반응을 빠르게 합니다. 부스트는 GPU 클럭을 높게 유지해 전력을 더 씁니다."),
    ("Reflex Frame Warp", "Reflex 프레임 워프"),
    ("Experimental. Shifts each frame to your latest aim. Needs an RTX GPU and an upscaler. Works with DLSS \
             frame generation or with frame generation off.", "실험 기능. 각 프레임을 최신 조준에 맞게 옮깁니다. RTX GPU와 업스케일러가 필요하고, DLSS 프레임 생성이나 프레임 생성 끔에서 동작합니다."),
    ("Detail", "디테일"),
    ("Lower this first if you run out of VRAM. Each step down halves the resolution of streamed textures.", "VRAM이 부족하면 이것부터 낮추세요. 한 단계마다 스트리밍 텍스처 해상도가 절반이 됩니다."),
    ("Draw distance", "시야 거리"),
    ("How far away objects and grass keep their detail. Below 100%, the game also hides more small objects.", "사물과 풀이 디테일을 유지하는 거리. 100% 미만이면 작은 사물도 더 숨깁니다."),
    ("Pedestrian density", "보행자 밀도"),
    ("Fewer pedestrians take load off the CPU in busy areas.", "보행자가 적으면 붐비는 곳에서 CPU 부담이 줄어듭니다."),
    ("Fewer moving and parked vehicles take load off the CPU in busy areas.", "주행·주차 차량이 적으면 붐비는 곳에서 CPU 부담이 줄어듭니다."),
    ("Effects", "효과"),
    ("Blurs fast movement.", "빠른 움직임을 흐리게 합니다."),
    ("Blurs whatever is outside the camera's focus, mostly in cutscenes.", "초점 밖을 흐리게 합니다. 주로 컷신에서."),
    ("Darkens the corners of the screen.", "화면 모서리를 어둡게 합니다."),
    ("Darkens the corners while you aim or drive fast.", "조준하거나 빠르게 달릴 때 모서리를 어둡게 합니다."),
    ("Darkens the borders of the picture. If the edges look blocky with this off, turn it back on.", "화면 가장자리를 어둡게 합니다. 끄고 가장자리가 깨져 보이면 다시 켜세요."),
    ("Shimmer above hot roads and engines.", "뜨거운 도로와 엔진 위의 아지랑이."),
    ("Rain fix", "비 수정"),
    ("Brings back missing rain in free roam. Missions and cutscenes keep their own rain.", "자유 이동 중 빠진 비를 되살립니다. 미션과 컷신의 비는 그대로입니다."),
    ("Experimental", "실험"),
    ("Neural Rendering", "뉴럴 렌더링"),
    ("DLSS 5 lighting for RTX GPUs. Needs Windows and an upscaler. Uses a lot of GPU power and VRAM. \
             Download the runtimes on the launcher's System page first.", "RTX GPU용 DLSS 5 조명. Windows와 업스케일러가 필요하고 GPU와 VRAM을 많이 씁니다. 먼저 런처 System 페이지에서 런타임을 받으세요."),
    ("Neural Rendering resolution", "뉴럴 렌더링 해상도"),
    ("Lower values reduce GPU work and soften fine detail. Your display resolution stays the same.", "낮추면 GPU 부담이 줄고 세부가 부드러워집니다. 디스플레이 해상도는 그대로입니다."),
    ("Screen", "화면"),
    ("Display mode", "디스플레이 모드"),
    ("Alt+Enter switches between them while you play.", "게임 중 Alt+Enter로 전환합니다."),
    ("The game sets this once when it starts. Change it in the launcher before you play.", "게임이 시작할 때 한 번 정합니다. 플레이 전에 런처에서 바꾸세요."),
    ("Frame rate limit", "프레임 제한"),
    ("A steady lower limit can feel smoother than a higher frame rate that jumps around.", "들쭉날쭉한 높은 프레임보다 안정된 낮은 제한이 더 부드럽게 느껴질 수 있습니다."),
    ("Brightness and HDR", "밝기와 HDR"),
    ("Higher values look darker.", "값이 클수록 어둡게 보입니다."),
    ("Turn on HDR in the Windows display settings first.", "먼저 Windows 디스플레이 설정에서 HDR을 켜세요."),
    ("Peak brightness", "최대 밝기"),
    ("Set this to your display's maximum brightness. Too high can turn highlights plain white.", "디스플레이의 최대 밝기로 맞추세요. 너무 높으면 밝은 부분이 하얗게 날아갑니다."),
    ("Picture brightness", "화면 밝기"),
    ("Overall brightness in HDR.", "HDR 전체 밝기."),
    ("Black level", "블랙 레벨"),
    ("Lower it for deeper blacks. Raise it if dark areas lose detail.", "낮추면 검정이 깊어지고, 어두운 곳 디테일이 사라지면 올리세요."),
    ("HUD brightness", "HUD 밝기"),
    ("Brightness of the HUD, the menus and these overlays.", "HUD, 메뉴, 이 오버레이의 밝기."),
    ("Camera", "카메라"),
    ("Shows your character's view on foot and in vehicles. F7 switches views while you play. \
             Requires game version 1.0.2.1.", "도보와 차량에서 캐릭터 시점으로 봅니다. 게임 중 F7로 전환. 게임 버전 1.0.2.1 필요."),
    ("First-person field of view", "1인칭 시야각"),
    ("How wide the view is, measured horizontally at 16:9. Zoom still works.", "16:9 기준 가로 시야 폭. 줌은 그대로 됩니다."),
    ("Overlays", "오버레이"),
    ("Performance overlay size", "성능 오버레이 크기"),
    ("Size of the F9 overlay. Large sizes shrink to fit your screen.", "F9 오버레이 크기. 크면 화면에 맞게 줄어듭니다."),
    ("Performance overlay position", "성능 오버레이 위치"),
    ("Choose which corner of the screen shows F9.", "F9를 표시할 화면 모서리."),
    ("Settings menu size", "설정 메뉴 크기"),
    ("Resize the F10 menu and its text. The menu stays centered.", "F10 메뉴와 글자 크기. 메뉴는 가운데에 있습니다."),
    ("Overlay opacity", "오버레이 불투명도"),
    ("Lower values show more of the game behind F9, F10 and notices. Text stays solid.", "낮추면 F9, F10, 알림 뒤로 게임이 더 비칩니다. 글자는 그대로입니다."),
    ("Performance alerts", "성능 알림"),
    ("Auto warns you when VRAM, memory or shader compilation lowers your FPS. \
             Always shows what is holding your FPS back at the top of the screen.", "자동은 VRAM, 메모리, 셰이더 컴파일이 FPS를 떨어뜨릴 때 알립니다. 항상은 FPS를 막는 원인을 화면 위에 계속 표시합니다."),
    ("Controller", "컨트롤러"),
    ("Left stick sensitivity", "왼쪽 스틱 감도"),
    ("Below 100% also reduces movement speed and steering at full tilt.", "100% 미만이면 끝까지 밀었을 때의 이동 속도와 조향도 줄어듭니다."),
    ("Left stick response", "왼쪽 스틱 반응"),
    ("Quadratic gives finer control near the center of the stick.", "이차 곡선은 스틱 중앙 근처를 더 섬세하게 합니다."),
    ("Right stick sensitivity", "오른쪽 스틱 감도"),
    ("Below 100% also lowers the top turn speed.", "100% 미만이면 최대 회전 속도도 낮아집니다."),
    ("Right stick response", "오른쪽 스틱 반응"),
    ("Rendering", "렌더링"),
    ("Render scale", "렌더 배율"),
    ("Render resolution when upscaling is TAAU.", "업스케일링이 TAAU일 때의 렌더 해상도."),
    ("Smooths jagged edges by blending several frames. Set to 0 to turn it off.", "여러 프레임을 섞어 계단 현상을 줄입니다. 0이면 끕니다."),
    ("The longest streak the blur can make.", "블러가 만들 수 있는 최대 길이."),
    ("Motion blur strength", "모션 블러 강도"),
    ("How strong the blur is.", "블러의 세기."),
    ("Frame Warp reach", "프레임 워프 범위"),
    ("The most Frame Warp can turn the view in one frame. Above 1.9° the screen edges can blur.", "프레임 워프가 한 프레임에 시점을 돌릴 수 있는 최대값. 1.9°를 넘으면 가장자리가 번질 수 있습니다."),
    ("How many display refreshes each frame lasts. Only sets the frame rate when the game's limit is zero.", "한 프레임이 유지되는 화면 주사 횟수. 게임의 제한이 0일 때만 프레임을 정합니다."),
    ("Shadows and ray tracing", "그림자와 레이 트레이싱"),
    ("Sun shadows", "태양 그림자"),
    ("Local light shadows", "주변 광원 그림자"),
    ("Quality of shadows cast by nearby lights.", "가까운 광원이 만드는 그림자 품질."),
    ("Quality of ray-traced shadows cast by the sun.", "태양이 만드는 RT 그림자 품질."),
    ("Quality of ray-traced shadows cast by nearby lights.", "가까운 광원이 만드는 RT 그림자 품질."),
    ("Uses ray tracing for shadows cast by distant lights.", "먼 광원의 그림자에 레이 트레이싱을 씁니다."),
    ("Uses ray tracing for shadows of moving objects.", "움직이는 물체의 그림자에 레이 트레이싱을 씁니다."),
    ("Ray-tracing detail", "레이 트레이싱 디테일"),
    ("Quality of the structures the game uses to trace rays through the scene.", "장면에 광선을 추적할 때 쓰는 구조의 품질."),
    ("On-screen sun shadows", "화면 공간 태양 그림자"),
    ("Quality of sun shadows calculated from what is visible on screen.", "화면에 보이는 것으로 계산하는 태양 그림자 품질."),
    ("Terrain shadows", "지형 그림자"),
    ("Quality of shadows calculated from the height of the terrain.", "지형 높이로 계산하는 그림자 품질."),
    ("See-through shadows", "반투명 그림자"),
    ("Quality of shadows cast by see-through surfaces.", "반투명 표면이 만드는 그림자 품질."),
    ("Tinted shadows", "색 있는 그림자"),
    ("Lets see-through surfaces tint their shadows.", "반투명 표면이 그림자에 색을 입힙니다."),
    ("Quality of shadows cast by grass.", "풀이 만드는 그림자 품질."),
    ("Lets objects cast long shadows.", "사물이 긴 그림자를 드리웁니다."),
    ("Lets particles cast shadows.", "파티클이 그림자를 드리웁니다."),
    ("Quality of the soft edges of shadows.", "그림자 가장자리의 부드러움 품질."),
    ("Lighting and fog", "조명과 안개"),
    ("Global illumination", "전역 조명"),
    ("Quality of light that bounces off surfaces.", "표면에서 튕기는 빛의 품질."),
    ("Fog and light shafts", "안개와 빛줄기"),
    ("Quality of effects such as fog and shafts of light.", "안개, 빛줄기 같은 효과의 품질."),
    ("Lighting", "조명"),
    ("Quality of the lighting in the scene.", "장면 조명 품질."),
    ("Fog lighting", "안개 조명"),
    ("Quality of the lighting in fog and other effects in the air.", "안개 등 공기 중 효과의 조명 품질."),
    ("Uncapped fog resolution", "안개 해상도 제한 해제"),
    ("Removes the resolution limit when tracing light through fog and similar effects.", "안개 같은 효과에 빛을 추적할 때 해상도 제한을 없앱니다."),
    ("Quality of light passing through leaves, cloth and other thin surfaces.", "잎, 천 같은 얇은 표면을 통과하는 빛의 품질."),
    ("Light under the skin", "피부 아래 빛"),
    ("Quality of light scattered just below surfaces such as skin.", "피부 같은 표면 바로 아래에서 퍼지는 빛의 품질."),
    ("Lens flare resolution", "렌즈 플레어 해상도"),
    ("Resolution of lens flares as a fraction of the screen size.", "화면 크기에 대한 렌즈 플레어 해상도 비율."),
    ("Time of day", "시간대"),
    ("Quality of lighting and other effects that change with the time of day.", "시간대에 따라 바뀌는 조명과 효과의 품질."),
    ("Water and reflections", "물과 반사"),
    ("Water", "물"),
    ("Quality of the water in the scene.", "장면의 물 품질."),
    ("Reflections", "반사"),
    ("Mirrors", "거울"),
    ("Quality of reflections in mirrors.", "거울 반사 품질."),
    ("Water lighting", "물 조명"),
    ("Quality of the lighting on water.", "물 위 조명 품질."),
    ("Width of the reflection on water, in pixels.", "물 반사 너비 (픽셀)."),
    ("Height of the reflection on water, in pixels.", "물 반사 높이 (픽셀)."),
    ("On-screen reflections on water", "물의 화면 공간 반사"),
    ("Uses what is visible on screen to draw reflections on water.", "화면에 보이는 것으로 물 반사를 그립니다."),
    ("Water movement", "물 움직임"),
    ("Surface waves", "수면 물결"),
    ("Quality of waves on the surface of the water.", "수면 물결 품질."),
    ("Water surface detail", "수면 디테일"),
    ("How finely the game divides the water surface into shapes.", "수면을 얼마나 잘게 나누는지."),
    ("Reflection and shading samples", "반사·음영 샘플 수"),
    ("How many samples the game takes from the screen for reflections and shading where light is blocked.", "반사와 빛이 가려진 곳의 음영에 화면에서 가져오는 샘플 수."),
    ("Textures and distance", "텍스처와 거리"),
    ("Grass distance", "풀 거리"),
    ("How far away grass keeps its detail.", "풀이 디테일을 유지하는 거리."),
    ("Object distance", "사물 거리"),
    ("How far away objects keep their detail.", "사물이 디테일을 유지하는 거리."),
    ("Texture distance", "텍스처 거리"),
    ("How far away textures keep their detail.", "텍스처가 디테일을 유지하는 거리."),
    ("High-detail material distance", "고품질 재질 거리"),
    ("How far away textures on high-detail materials keep their detail.", "고품질 재질 텍스처가 디테일을 유지하는 거리."),
    ("Medium-detail material distance", "중간 재질 거리"),
    ("How far away textures on medium-detail materials keep their detail.", "중간 재질 텍스처가 디테일을 유지하는 거리."),
    ("Low-detail material distance", "저품질 재질 거리"),
    ("How far away textures on low-detail materials keep their detail.", "저품질 재질 텍스처가 디테일을 유지하는 거리."),
    ("Building texture distance", "건물 텍스처 거리"),
    ("How far away building textures keep their detail.", "건물 텍스처가 디테일을 유지하는 거리."),
    ("Object texture distance", "사물 텍스처 거리"),
    ("How far away object textures keep their detail.", "사물 텍스처가 디테일을 유지하는 거리."),
    ("Detailed model texture distance", "고품질 모델 텍스처 거리"),
    ("How far away textures on high-detail models keep their detail.", "고품질 모델 텍스처가 디테일을 유지하는 거리."),
    ("Standalone model texture distance", "단독 모델 텍스처 거리"),
    ("How far away textures keep their detail on high-detail models without a parent model.", "상위 모델이 없는 고품질 모델의 텍스처가 디테일을 유지하는 거리."),
    ("Distant model textures", "원거리 모델 텍스처"),
    ("How far away textures on distant models keep their detail.", "원거리 모델 텍스처가 디테일을 유지하는 거리."),
    ("Far model textures, level 1", "먼 모델 텍스처, 1단계"),
    ("How far away textures keep their detail on the first level of far models.", "먼 모델 1단계의 텍스처가 디테일을 유지하는 거리."),
    ("Far model textures, level 2", "먼 모델 텍스처, 2단계"),
    ("How far away textures keep their detail on the second level of far models.", "먼 모델 2단계의 텍스처가 디테일을 유지하는 거리."),
    ("Far model textures, level 3", "먼 모델 텍스처, 3단계"),
    ("How far away textures keep their detail on the third level of far models.", "먼 모델 3단계의 텍스처가 디테일을 유지하는 거리."),
    ("Far model textures, level 4", "먼 모델 텍스처, 4단계"),
    ("How far away textures keep their detail on the fourth level of far models.", "먼 모델 4단계의 텍스처가 디테일을 유지하는 거리."),
    ("Engine texture quality", "엔진 텍스처 품질"),
    ("No part of the game is known to read this texture quality setting.", "게임에서 이 텍스처 품질 설정을 읽는 곳이 확인되지 않았습니다."),
    ("Texture streaming", "텍스처 스트리밍"),
    ("Quality of texture loading as you move through the world.", "월드를 이동할 때 텍스처를 불러오는 품질."),
    ("Texture upgrades per frame", "프레임당 텍스처 향상"),
    ("How many textures can switch to a higher level of detail in one frame.", "한 프레임에 더 높은 디테일로 바뀔 수 있는 텍스처 수."),
    ("Texture detail bias", "텍스처 디테일 보정"),
    ("Negative values sharpen textures and positive values soften them.", "음수는 텍스처를 선명하게, 양수는 부드럽게 합니다."),
    ("Decoration texture resolution", "장식 텍스처 해상도"),
    ("Resolution of decoration textures as a fraction of their full size.", "원래 크기에 대한 장식 텍스처 해상도 비율."),
    ("Small object cutoff", "작은 사물 생략 기준"),
    ("Objects smaller than this are hidden, so lower values keep more objects visible.", "이보다 작은 사물은 숨기므로, 낮출수록 사물이 더 보입니다."),
    ("Distant stand-ins", "원거리 대체 이미지"),
    ("Quality of the flat images that stand in for distant objects.", "먼 사물을 대신하는 평면 이미지 품질."),
    ("Engine sharpening", "엔진 선명화"),
    ("No part of the game is known to read this extra sharpening strength.", "게임에서 이 추가 선명도 값을 읽는 곳이 확인되지 않았습니다."),
    ("World, vehicles and people", "월드, 차량, 인물"),
    ("Particles", "파티클"),
    ("Quality of particles such as smoke, sparks and dust.", "연기, 불꽃, 먼지 같은 파티클 품질."),
    ("Trees", "나무"),
    ("Quality of the trees in the scene.", "장면의 나무 품질."),
    ("How many vehicles can appear in high detail at once.", "동시에 고품질로 표시할 수 있는 차량 수."),
    ("Adjusts the level of detail the game chooses for vehicles.", "게임이 차량에 고르는 디테일 수준을 조정합니다."),
    ("Highest texture quality allowed for vehicles.", "차량 텍스처 최고 품질."),
    ("Shows damage to vehicles and objects.", "차량과 사물의 파손을 표시합니다."),
    ("Character texture limit", "인물 텍스처 한도"),
    ("Highest texture quality allowed for people.", "인물 텍스처 최고 품질."),
    ("Accessory texture limit", "소품 텍스처 한도"),
    ("Highest texture quality allowed for people's accessories.", "인물 소품 텍스처 최고 품질."),
    ("Highest texture quality allowed for weapons.", "무기 텍스처 최고 품질."),
    ("How much GPU memory the game sets aside for hair.", "머리카락에 할당하는 GPU 메모리."),
    ("Hair movement", "머리카락 움직임"),
    ("Fur", "털"),
    ("Quality of the fur the game draws.", "털 품질."),
    ("Extra tree geometry", "나무 추가 형상"),
    ("Divides tree surfaces into smaller shapes for finer detail.", "나무 표면을 잘게 나눠 디테일을 높입니다."),
    ("Surface detail", "표면 디테일"),
    ("How finely the game divides surfaces into smaller shapes.", "표면을 얼마나 잘게 나누는지."),
    ("Surface depth", "표면 깊이감"),
    ("Quality of the depth effect that makes flat textures look uneven.", "평평한 텍스처를 울퉁불퉁하게 보이게 하는 효과의 품질."),
    ("Decals", "데칼"),
    ("Quality of markings applied to surfaces.", "표면에 입히는 자국의 품질."),
    ("Snow, mud and sand", "눈, 진흙, 모래"),
    ("Quality of surfaces that change shape, such as snow, mud and sand.", "눈, 진흙, 모래처럼 모양이 바뀌는 표면의 품질."),
    ("Smooth map edges", "지도 경계 부드럽게"),
    ("Uses multiple samples per pixel to smooth edges on the map.", "픽셀당 여러 샘플로 지도의 경계를 부드럽게 합니다."),
    ("Lets the GPU shade different parts of the picture at different levels of detail.", "화면 부분마다 다른 디테일로 셰이딩합니다."),
    ("Lets the game send calculations to a separate GPU queue.", "계산을 별도 GPU 큐로 보냅니다."),
    ("Lets the game use separate queues for data transfers.", "데이터 전송에 별도 큐를 씁니다."),
    ("No part of the game is known to read this second frame rate setting.", "게임에서 이 두 번째 프레임 설정을 읽는 곳이 확인되지 않았습니다."),
    ("Engine graphics preset", "엔진 그래픽 프리셋"),
    ("No part of the game is known to read this graphics preset number.", "게임에서 이 그래픽 프리셋 번호를 읽는 곳이 확인되지 않았습니다."),
    ("Top left", "왼쪽 위"),
    ("Top right", "오른쪽 위"),
    ("Bottom left", "왼쪽 아래"),
    ("Bottom right", "오른쪽 아래"),
    ("Half", "절반"),
    ("Quarter", "4분의 1"),
    ("Full", "전체"),
    ("Boost", "부스트"),
    ("Native", "네이티브"),
    ("Ultra quality", "초고품질"),
    ("Quality", "품질"),
    ("Balanced", "균형"),
    ("Performance", "성능"),
    ("Ultra performance", "초고성능"),
    ("Borderless", "테두리 없음"),
    ("Windowed", "창 모드"),
    ("Linear", "선형"),
    ("Quadratic", "이차 곡선"),
    ("Always", "항상"),
    ("Low", "낮음"),
    ("Medium", "중간"),
    ("High", "높음"),
    ("Ultra", "최고"),
    ("HDR peak brightness", "HDR 최대 밝기"),
    ("HDR black level", "HDR 블랙 레벨"),
    ("HDR brightness", "HDR 밝기"),
    ("HDR HUD brightness", "HDR HUD 밝기"),
    ("Neural Rendering (DLSS 5)", "뉴럴 렌더링 (DLSS 5)"),
    ("Reflex 2 Frame Warp", "Reflex 2 프레임 워프"),
    ("First-person FOV", "1인칭 시야각"),
    ("Rain Fix override (F10)", "비 수정 덮어쓰기 (F10)"),
    ("Perf Alerts", "성능 알림"),
    ("Left stick curve", "왼쪽 스틱 곡선"),
    ("Right stick curve", "오른쪽 스틱 곡선"),
    ("Reset to default", "기본값으로"),
    ("Close", "닫기"),
    ("Resolution", "해상도"),
    ("Window mode", "창 모드"),
    ("HDR10", "HDR10"),
    ("Frame-rate cap", "프레임 제한"),
    ("Upscaler", "업스케일러"),
    ("Upscaler mode", "업스케일러 모드"),
    ("Upscaler sharpening", "업스케일 선명도"),
    ("DLSS sharpener", "DLSS 선명화 필터"),
    ("Ray Reconstruction", "레이 재구성 (RR)"),
    ("Frame generation", "프레임 생성"),
    ("Frame generator", "프레임 생성 방식"),
    ("NVIDIA Reflex", "NVIDIA Reflex"),
    ("Reflex 2 Frame Warp (Experimental)", "Reflex 2 프레임 워프 (실험)"),
    ("Texture detail", "텍스처 디테일"),
    ("Depth of field", "피사계 심도"),
    ("First-person view", "1인칭 시점"),
    ("Vignette", "비네트"),
    ("Aim and speed vignette", "조준/속도 비네트"),
    ("Dark screen edges", "화면 가장자리 어둡게"),
    ("Heat haze", "아지랑이"),
    ("Draw distance scale", "시야 거리 배율"),
    ("Crowd density", "보행자 밀도"),
    ("Traffic density", "차량 밀도"),
    ("Render scale (title's)", "렌더 배율 (게임 자체)"),
    ("Temporal anti-aliasing", "TAA (시간적 안티앨리어싱)"),
    ("Motion blur", "모션 블러"),
    ("Motion blur limit", "모션 블러 길이 제한"),
    ("Motion blur scale", "모션 블러 강도"),
    ("Gamma", "감마"),
    ("Sync interval", "동기화 간격"),
    ("Desired frame rate", "목표 프레임"),
    ("Sun shadow quality", "태양 그림자 품질"),
    ("Global illumination quality", "전역 조명 품질"),
    ("Graphics quality preset", "그래픽 품질 프리셋"),
    ("Lighting quality", "조명 품질"),
    ("Local shadow quality", "주변 광원 그림자 품질"),
    ("Mirror quality", "거울 품질"),
    ("Particle quality", "파티클 품질"),
    ("Reflection quality", "반사 품질"),
    ("Subsurface scattering", "표면하 산란"),
    ("Tessellation", "테셀레이션"),
    ("Texture quality", "텍스처 품질"),
    ("Volumetrics quality", "볼류메트릭 품질"),
    ("Water quality", "물 품질"),
    ("Asynchronous compute", "비동기 컴퓨트"),
    ("Light through thin surfaces", "얇은 표면 투과광"),
    ("Ray-tracing structure quality", "레이 트레이싱 구조 품질"),
    ("Damage models", "파손 모델"),
    ("Decal quality", "데칼 품질"),
    ("Decoration texture shift", "장식 텍스처 축소"),
    ("Deep surface quality", "변형 지면 품질"),
    ("Sun screen-space shadows", "태양 화면 공간 그림자"),
    ("Fur display quality", "털 표시 품질"),
    ("Grass detail distance", "풀 디테일 거리"),
    ("Hair memory budget", "머리카락 메모리 예산"),
    ("Hair simulation quality", "머리카락 시뮬레이션 품질"),
    ("Object detail distance", "사물 디테일 거리"),
    ("Texture distance, all", "텍스처 거리, 전체"),
    ("Texture distance, high mat.", "텍스처 거리, 고품질 재질"),
    ("Texture distance, medium mat.", "텍스처 거리, 중간 재질"),
    ("Texture distance, low mat.", "텍스처 거리, 저품질 재질"),
    ("Texture distance, buildings", "텍스처 거리, 건물"),
    ("Texture distance, objects", "텍스처 거리, 사물"),
    ("Texture distance, HD models", "텍스처 거리, HD 모델"),
    ("Texture distance, lone HD", "텍스처 거리, 단독 HD"),
    ("Texture distance, distant", "텍스처 거리, 원거리"),
    ("Texture distance, far 1", "텍스처 거리, 먼 곳 1"),
    ("Texture distance, far 2", "텍스처 거리, 먼 곳 2"),
    ("Texture distance, far 3", "텍스처 거리, 먼 곳 3"),
    ("Texture distance, far 4", "텍스처 거리, 먼 곳 4"),
    ("Small object cull size", "작은 사물 생략 크기"),
    ("Texture upgrades a frame", "프레임당 텍스처 향상"),
    ("Texture streaming quality", "텍스처 스트리밍 품질"),
    ("Lens flare resolution shift", "렌즈 플레어 해상도 축소"),
    ("People texture limit", "인물 텍스처 한도"),
    ("People props texture limit", "인물 소품 텍스처 한도"),
    ("Parallax occlusion quality", "시차 차폐 품질"),
    ("Ray-traced sun shadows", "RT 태양 그림자"),
    ("Ray-traced local shadows", "RT 주변 광원 그림자"),
    ("Ray-traced distant lights", "RT 원거리 광원 그림자"),
    ("Ray-traced moving shadows", "RT 움직이는 물체 그림자"),
    ("See-through shadow quality", "반투명 그림자 품질"),
    ("Tinted see-through shadows", "색 있는 반투명 그림자"),
    ("Grass shadows", "풀 그림자"),
    ("Long shadows", "긴 그림자"),
    ("Particle shadows", "파티클 그림자"),
    ("Soft shadows", "부드러운 그림자"),
    ("Sharpening strength (adv.)", "선명도 강도 (고급)"),
    ("Screen-space samples", "화면 공간 샘플 수"),
    ("Transfer queues", "전송 큐"),
    ("Tree quality", "나무 품질"),
    ("Tree tessellation", "나무 테셀레이션"),
    ("Imposter quality", "임포스터 품질"),
    ("Vehicle detail bias", "차량 디테일 보정"),
    ("Vehicle texture limit", "차량 텍스처 한도"),
    ("High-detail vehicles", "고품질 차량 수"),
    ("Volumetric lighting quality", "볼류메트릭 조명 품질"),
    ("Volumetric full resolution", "볼류메트릭 전체 해상도"),
    ("Water lighting quality", "물 조명 품질"),
    ("Water reflection width", "물 반사 너비"),
    ("Water reflection height", "물 반사 높이"),
    ("Water screen-space reflection", "물 화면 공간 반사"),
    ("Water simulation quality", "물 시뮬레이션 품질"),
    ("Water wave simulation", "물결 시뮬레이션"),
    ("Water tessellation", "물 테셀레이션"),
    ("Weapon texture limit", "무기 텍스처 한도"),
    ("Height-map shadow quality", "높이 맵 그림자 품질"),
    ("Map multisampling", "지도 멀티샘플링"),
    ("Variable-rate shading", "가변 속도 셰이딩"),
    ("Time-of-day quality", "시간대 효과 품질"),
    ("Texture level bias", "텍스처 레벨 보정"),
    ("Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it).", "게임이 출력하는 크기: 창, 백 버퍼, 출력 크기를 따르는 버퍼에 적용됨 (렌더 크기는 이 중 일부)."),
    ("Borderless: fills the whole monitor with Direct Flip and instant Alt+Tab (default). Windowed: standard movable window with a frame. Alt+Enter toggles while playing.", "테두리 없음: 모니터 전체, Direct Flip, 빠른 Alt+Tab (기본). 창 모드: 움직일 수 있는 일반 창. 게임 중 Alt+Enter로 전환."),
    ("HDR10 output (BT.2020 PQ). Requires Windows HDR turned on for your display; falls back cleanly to SDR otherwise.", "HDR10 출력 (BT.2020 PQ). 디스플레이의 Windows HDR이 켜져 있어야 함, 꺼져 있으면 SDR로 출력."),
    ("Frames a second the title aims for: the frame interval it asks for and the least step of its game clock.", "게임이 목표로 하는 초당 프레임: 프레임 간격과 게임 시계의 최소 단위가 됨."),
    ("Game Default (TAAU) uses the game's upscaler. At 1920x1080 it renders at 1280x720. Select DLSS, FSR or XeSS to change the render scale.", "게임 기본값 (TAAU)은 게임 자체 업스케일러 사용, 1920x1080이면 1280x720으로 렌더. DLSS, FSR, XeSS로 렌더 배율 변경."),
    ("Native uses DLAA with DLSS. Series S supports up to 2560x1440 (experimental). At 1920x1080, Quality renders at 1280x720.", "네이티브는 DLSS에서 DLAA 사용. Series S는 2560x1440까지 (실험). 1920x1080에서 품질 모드는 1280x720으로 렌더."),
    ("Sharpening strength for the upscaled picture (off to 1.0): runs AMD RCAS or CAS under DLSS, FSR's own RCAS under FSR, none with the title's own upscaler.", "업스케일 화면 선명도 (끔~1.0): DLSS는 AMD RCAS/CAS, FSR은 자체 RCAS 사용, 게임 자체 업스케일러에는 적용 안 됨."),
    ("Sharpening filter used with DLSS: AMD RCAS (anti-ringing + denoise, default) or AMD CAS (contrast-adaptive micro-contrast). Switches live.", "DLSS와 함께 쓰는 선명화 필터: AMD RCAS (링잉 억제+노이즈 제거, 기본) 또는 AMD CAS (대비 적응형). 즉시 전환."),
    ("Use DLSS to denoise ray-traced reflections and shadows. Requires nvngx_dlssd.dll. The title's spatial filters are configured at startup.", "DLSS로 레이 트레이싱 반사와 그림자의 노이즈 제거. nvngx_dlssd.dll 필요. 게임의 공간 필터는 시작할 때 설정됨."),
    ("Pictures generated between the title's frames: one, two or three to each (2x to 4x; FSR is 2x; XeSS is 2x on NVIDIA/AMD and up to 4x on Intel Arc). Needs DLSS, FSR or XeSS upscaling.", "게임 프레임 사이에 생성할 프레임 수 (2x~4x, FSR은 2x, XeSS는 NVIDIA/AMD 2x, Intel Arc 최대 4x). DLSS, FSR, XeSS 업스케일 필요."),
    ("What generates the pictures between the title's frames: NVIDIA DLSS frame generation (Streamline; RTX 40/50 or MFG-Unlocker), AMD FSR (2x on any card), or Intel XeSS (2x on NVIDIA/AMD, 2x-4x on Intel Arc; libxess_fg.dll + libxell.dll in xess\\ beside vodka.exe; takes effect on restart).", "프레임 생성 방식: NVIDIA DLSS (RTX 40/50 또는 MFG-Unlocker), AMD FSR (모든 카드 2x), Intel XeSS (xess 폴더 DLL 필요, 재시작 시 적용)."),
    ("The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards.", "드라이버가 각 프레임의 게임 처리를 최대한 늦게 시작해 입력 반응이 빨라짐. 부스트는 GPU를 최고 클럭으로 유지. NVIDIA 전용."),
    ("Experimental NVIDIA Reflex 2 Frame Warp (requires nvngx_latewarp.dll in dlss/ or streamline/). Warps each HUDless 3D frame to your latest camera aim right before display while keeping the HUD unwarped. Best in 1st-person at high FPS without Frame Gen. Off by default.", "실험 기능, nvngx_latewarp.dll 필요. 표시 직전 HUD를 뺀 화면을 최신 시점에 맞게 보정. 1인칭, 높은 FPS, 프레임 생성 끔에 적합. 기본 끔."),
    ("Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the panel, F9).", "모든 거리의 텍스처를 1~2단계 낮춤. 한 단계마다 가까운 텍스처의 VRAM 사용량이 약 4분의 3 줄어듦. VRAM이 부족할 때 사용 (F9의 VRAM 줄)."),
    ("Experimental. Off: no depth-of-field blur, everything stays in focus.", "실험 기능. 끔: 피사계 심도 흐림이 없어지고 모든 곳에 초점이 맞음."),
    ("Switches to the character's view on foot and while driving. F7 also toggles it. Game build 1.0.2.1 only.", "도보와 운전 중 캐릭터 시점으로 전환. F7로도 전환 가능. 게임 빌드 1.0.2.1 전용."),
    ("Experimental. Off: the corners of the picture are not darkened (the final pass runs a little slower).", "실험 기능. 끔: 화면 모서리를 어둡게 하지 않음 (마지막 처리 단계가 조금 느려짐)."),
    ("Experimental, game build 1.0.2.1 only. Off: no dark vignette when aiming or moving fast; the exposure then stays as it is too.", "실험 기능, 게임 빌드 1.0.2.1 전용. 끔: 조준하거나 빠르게 이동할 때 어두운 비네트가 없고 노출도 그대로 유지."),
    ("Experimental, partial: if square blocks show, turn it back on. Off: the top, bottom and sides are not darkened.", "실험 기능, 부분 적용: 네모난 블록이 보이면 다시 켤 것. 끔: 화면 위, 아래, 옆을 어둡게 하지 않음."),
    ("Experimental. Off: skips heat shimmer distortion while keeping sky and atmosphere intact.", "실험 기능. 끔: 하늘과 대기는 그대로 두고 아지랑이 왜곡만 없앰."),
    ("Scales object and grass detail distances and raises small-object culling below 100% to cut CPU draw calls live.", "사물과 풀 디테일 거리 배율. 100% 미만이면 작은 사물도 더 생략해 CPU 드로우 콜을 즉시 줄임."),
    ("Scales ambient pedestrian and scenario spawn density live (0% to 150%) to cut CPU AI and draw load (1.0.2.1).", "주변 보행자와 상황 연출 등장 밀도 (0%~150%), CPU의 AI와 드로우 부담을 즉시 줄임 (1.0.2.1)."),
    ("Scales road and parked vehicle spawn density live (0% to 150%) to cut CPU simulation and draw load (1.0.2.1).", "도로 주행 차량과 주차 차량 등장 밀도 (0%~150%), CPU의 시뮬레이션과 드로우 부담을 즉시 줄임 (1.0.2.1)."),
    ("The title's own render size as a part of the output size; while DLSS or FSR upscales its size is used instead.", "출력 크기에 대한 게임 자체 렌더 크기 비율. DLSS나 FSR로 업스케일할 때는 그쪽 크기를 사용."),
    ("The title's temporal anti-aliasing: 0 turns it off, above 0 on (1 is the title's default).", "게임의 TAA: 0은 끔, 0보다 크면 켬 (게임 기본값은 1)."),
    ("The title's motion blur.", "게임의 모션 블러."),
    ("Longest blur, the limit of the motion blur's length (the title's default is 16).", "모션 블러 길이의 최대값 (게임 기본값은 16)."),
    ("Strength of the motion blur, a factor on its length (the title's default is 1).", "모션 블러 강도, 길이에 곱하는 값 (게임 기본값은 1)."),
    ("The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).", "화면 감마, 게임 기본값 15에서 2.4 (감마 x 0.0533 + 1.6)."),
    ("Display refreshes a frame; it sets the frame rate only while the frame-rate cap is 0.", "한 프레임당 화면 주사 횟수. 프레임 제한이 0일 때만 프레임 속도를 정함."),
    ("A frame rate the title keeps beside the cap; no reader of it was found.", "게임이 제한과 별도로 가진 프레임 값. 사용하는 곳을 찾지 못함."),
    ("Quality of the sun's shadows.", "태양 그림자 품질."),
    ("Quality of the global illumination.", "전역 조명 품질."),
    ("The title's graphics preset number; no reader of it was found.", "게임의 그래픽 프리셋 번호. 사용하는 곳을 찾지 못함."),
    ("Quality of the lighting.", "조명 품질."),
    ("Quality of the shadows of local lights.", "주변 광원 그림자 품질."),
    ("Quality of mirror reflections.", "거울 반사 품질."),
    ("Quality of particles.", "파티클 품질."),
    ("Quality of reflections.", "반사 품질."),
    ("Quality of subsurface scattering (skin and the like).", "표면하 산란 품질 (피부 등)."),
    ("Tessellation level.", "테셀레이션 수준."),
    ("Texture quality; no reader of it was found.", "텍스처 품질. 사용하는 곳을 찾지 못함."),
    ("Quality of volumetric effects (fog, light shafts).", "볼류메트릭 효과 품질 (안개, 빛줄기)."),
    ("Quality of water.", "물 품질."),
    ("Lets the title run work on its asynchronous compute queue.", "게임이 비동기 컴퓨트 큐로 작업하게 함."),
    ("Quality of light through thin surfaces (leaves, cloth).", "얇은 표면 (잎, 천)을 통과하는 빛의 품질."),
    ("Quality of the ray-tracing structures.", "레이 트레이싱 구조 품질."),
    ("Damage models of vehicles and objects.", "차량과 사물의 파손 모델."),
    ("Quality of decals.", "데칼 품질."),
    ("Resolution of decoration textures, as a power-of-two shift down.", "장식 텍스처 해상도, 2의 거듭제곱 단위로 낮춤."),
    ("Quality of deep surfaces (snow, mud, sand that deforms).", "변형되는 지면 (눈, 진흙, 모래) 품질."),
    ("Quality of the sun's screen-space shadows.", "태양 화면 공간 그림자 품질."),
    ("Quality of fur.", "털 품질."),
    ("Distance scale of grass detail.", "풀 디테일 거리 배율."),
    ("Memory budget of hair on the card.", "머리카락에 쓰는 VRAM 예산."),
    ("Quality of the hair simulation.", "머리카락 시뮬레이션 품질."),
    ("Distance scale of object detail.", "사물 디테일 거리 배율."),
    ("Texture detail distance scale, all textures.", "텍스처 디테일 거리 배율, 모든 텍스처."),
    ("Texture detail distance scale, high-detail materials.", "텍스처 디테일 거리 배율, 고품질 재질."),
    ("Texture detail distance scale, medium-detail materials.", "텍스처 디테일 거리 배율, 중간 재질."),
    ("Texture detail distance scale, low-detail materials.", "텍스처 디테일 거리 배율, 저품질 재질."),
    ("Texture detail distance scale, buildings.", "텍스처 디테일 거리 배율, 건물."),
    ("Texture detail distance scale, objects.", "텍스처 디테일 거리 배율, 사물."),
    ("Texture detail distance scale, high-detail models.", "텍스처 디테일 거리 배율, 고품질 모델."),
    ("Texture detail distance scale, high-detail models without a parent.", "텍스처 디테일 거리 배율, 상위 모델이 없는 고품질 모델."),
    ("Texture detail distance scale, distant models.", "텍스처 디테일 거리 배율, 원거리 모델."),
    ("Texture detail distance scale, far models, level 1.", "텍스처 디테일 거리 배율, 먼 모델 1단계."),
    ("Texture detail distance scale, far models, level 2.", "텍스처 디테일 거리 배율, 먼 모델 2단계."),
    ("Texture detail distance scale, far models, level 3.", "텍스처 디테일 거리 배율, 먼 모델 3단계."),
    ("Texture detail distance scale, far models, level 4.", "텍스처 디테일 거리 배율, 먼 모델 4단계."),
    ("Size under which small objects are not drawn.", "이 크기보다 작은 사물은 그리지 않음."),
    ("Texture detail upgrades the streamer makes a frame at most.", "스트리머가 한 프레임에 올리는 텍스처 디테일 최대 개수."),
    ("Quality of texture streaming.", "텍스처 스트리밍 품질."),
    ("Resolution of lens flares, as a power-of-two division of the screen.", "렌즈 플레어 해상도, 화면을 2의 거듭제곱으로 나눈 값."),
    ("Highest texture quality of people.", "인물 텍스처 최고 품질."),
    ("Highest texture quality of people's props.", "인물 소품 텍스처 최고 품질."),
    ("Quality of parallax occlusion mapping.", "시차 차폐 매핑 품질."),
    ("Ray-traced shadows of the sun.", "레이 트레이싱 태양 그림자."),
    ("Ray-traced shadows of local lights.", "레이 트레이싱 주변 광원 그림자."),
    ("Ray-traced shadows of distant lights.", "레이 트레이싱 원거리 광원 그림자."),
    ("Ray-traced shadows of moving objects.", "레이 트레이싱 움직이는 물체 그림자."),
    ("Quality of shadows of see-through surfaces.", "반투명 표면 그림자 품질."),
    ("Tinted shadows of see-through surfaces.", "반투명 표면의 색 있는 그림자."),
    ("Quality of grass shadows.", "풀 그림자 품질."),
    ("Long shadows.", "긴 그림자."),
    ("Shadows of particles.", "파티클 그림자."),
    ("Soft shadows.", "부드러운 그림자."),
    ("A second sharpening strength, of the advanced part; no reader of it was found.", "고급 설정의 두 번째 선명도 강도. 사용하는 곳을 찾지 못함."),
    ("Samples of the screen-space reflection and occlusion.", "화면 공간 반사와 차폐 샘플 수."),
    ("Lets the title use its transfer queues.", "게임이 전송 큐를 쓰게 함."),
    ("Quality of trees.", "나무 품질."),
    ("Tessellation of trees.", "나무 테셀레이션."),
    ("Quality of imposters (flat stand-ins for distant objects).", "임포스터 (먼 사물을 대신하는 평면) 품질."),
    ("Detail bias of vehicles.", "차량 디테일 보정값."),
    ("Highest texture quality of vehicles.", "차량 텍스처 최고 품질."),
    ("Vehicles in high detail at once.", "동시에 고품질로 표시하는 차량 수."),
    ("Quality of the lighting of volumetric effects.", "볼류메트릭 효과의 조명 품질."),
    ("Ray marching of volumetric effects at an unclamped resolution.", "볼류메트릭 효과를 해상도 제한 없이 레이 마칭."),
    ("Quality of the lighting of water.", "물 조명 품질."),
    ("Width of the water reflection.", "물 반사 너비."),
    ("Height of the water reflection.", "물 반사 높이."),
    ("Screen-space reflections on water.", "물의 화면 공간 반사."),
    ("Quality of the water simulation.", "물 시뮬레이션 품질."),
    ("Quality of the water surface wave simulation.", "수면 물결 시뮬레이션 품질."),
    ("Tessellation of water.", "물 테셀레이션."),
    ("Highest texture quality of weapons.", "무기 텍스처 최고 품질."),
    ("Quality of the world height-map shadows.", "월드 높이 맵 그림자 품질."),
    ("Multisampling of the map.", "지도 멀티샘플링."),
    ("Variable-rate shading.", "가변 속도 셰이딩."),
    ("Quality of the time-of-day effects.", "시간대 효과 품질."),
    ("Texture level bias added by hand (below 0 sharper, above 0 blurrier).", "직접 더하는 텍스처 레벨 보정 (0 미만 선명, 0 초과 흐림)."),
    ("the title makes its window and back buffers at this size once, at start", "게임이 시작할 때 창과 백 버퍼를 한 번 만듦"),
    ("the title queries HDR capability once at startup", "게임이 시작할 때 HDR 지원을 한 번 확인함"),
    ("the title's shaders are translated with it once, at start", "시작할 때 셰이더를 이 설정으로 한 번 변환함"),
    ("the title's code is patched for it once, before it runs", "게임 실행 전에 코드를 한 번 패치함"),
    ("no hook of the condition of the settings manager's update", "설정 관리자 갱신 조건 후킹 없음"),
    ("none of DLSS, FSR and XeSS is there, or no hook of the title's frame reset", "DLSS, FSR, XeSS가 없거나 프레임 리셋 후킹 없음"),
    ("off", "끔"),
    ("on", "켬"),
    ("low", "낮음"),
    ("medium", "중간"),
    ("high", "높음"),
    ("ultra", "최고"),
    ("borderless", "테두리 없음"),
    ("windowed", "창 모드"),
    ("native", "네이티브"),
    ("ultra quality", "초고품질"),
    ("quality", "품질"),
    ("balanced", "균형"),
    ("performance", "성능"),
    ("ultra performance", "초고성능"),
    ("boost", "부스트"),
    ("full", "원본"),
    ("1 level down", "1단계 낮춤"),
    ("2 levels down", "2단계 낮춤"),
    ("DLSS where the card has it, else FSR", "DLSS, 없으면 FSR"),
    ("Game Default (TAAU)", "게임 기본값 (TAAU)"),
    ("auto (1.5s)", "자동 (1.5초)"),
    ("auto", "자동"),
    ("keys", "키보드"),
    ("default", "기본값"),
    ("title", "게임 값"),
    ("Move / Gas (LS Up)", "이동 / 가속 (LS 위)"),
    ("Back / Brake (LS Down)", "후진 / 브레이크 (LS 아래)"),
    ("Strafe / Steer Left", "옆걸음 / 왼쪽 조향"),
    ("Strafe / Steer Right", "옆걸음 / 오른쪽 조향"),
    ("Auto-Sprint (Optional)", "자동 달리기 (선택)"),
    ("Shoot / Right Trigger", "사격 / 오른쪽 트리거"),
    ("Aim / Left Trigger", "조준 / 왼쪽 트리거"),
    ("Sprint / Confirm (A)", "달리기 / 확인 (A)"),
    ("Reload / Cancel (B)", "재장전 / 취소 (B)"),
    ("Jump / Melee (X)", "점프 / 근접 (X)"),
    ("Enter / Exit Vehicle (Y)", "차량 타기 / 내리기 (Y)"),
    ("Weapon Wheel / Loadout (LB)", "무기 휠 / 장비 (LB)"),
    ("Cover / Car Fire (RB)", "엄폐 / 차량 사격 (RB)"),
    ("Crouch / Horn (LS)", "웅크리기 / 경적 (LS)"),
    ("Look Behind (RS)", "뒤돌아보기 (RS)"),
    ("Focus / Special (LS+RS)", "집중 / 특수 (LS+RS)"),
    ("Pause / Menu (Start)", "일시정지 / 메뉴 (Start)"),
    ("Camera / Map (View)", "카메라 / 지도 (View)"),
    ("D-Pad Up (Phone)", "방향키 위 (휴대폰)"),
    ("D-Pad Down", "방향키 아래"),
    ("D-Pad Left", "방향키 왼쪽"),
    ("D-Pad Right / Interact", "방향키 오른쪽 / 상호작용"),
    ("Driving Handbrake (A)", "운전 핸드브레이크 (A)"),
    ("Aircraft Yaw Left (X)", "항공기 왼쪽 요 (X)"),
    ("Aircraft Yaw Right (B)", "항공기 오른쪽 요 (B)"),
    ("Vehicle Headlights (Native)", "차량 전조등 (네이티브)"),
    ("Quick Throw / Detonate", "빠른 투척 / 기폭"),
    ("Switch Shoulder (Aiming)", "어깨 전환 (조준 중)"),
    ("Swim Dive (Native)", "잠수 (네이티브)"),
    ("Vehicle Drive-By Aim", "차량 드라이브 바이 조준"),
    ("Mouse -> Right Stick", "마우스 -> 오른쪽 스틱"),
    ("Right Stick Up (Minigame)", "오른쪽 스틱 위 (미니게임)"),
    ("Right Stick Down (Minigame)", "오른쪽 스틱 아래 (미니게임)"),
    ("Right Stick Left (Minigame)", "오른쪽 스틱 왼쪽 (미니게임)"),
    ("Right Stick Right (Minigame)", "오른쪽 스틱 오른쪽 (미니게임)"),
    ("Move forward on foot, accelerate in vehicles when KeyboardDriving=1.", "도보 전진, KeyboardDriving=1이면 차량 가속."),
    ("Move backward on foot, brake/reverse in vehicles when KeyboardDriving=1.", "도보 후진, KeyboardDriving=1이면 차량 브레이크/후진."),
    ("Left stick left.", "왼쪽 스틱 왼쪽."),
    ("Left stick right.", "왼쪽 스틱 오른쪽."),
    ("Optional dedicated sprint key while moving (uses SprintMode: tap/holda/click/hold). Default none since A = Shift, Enter.", "이동 중 쓰는 별도 달리기 키 (SprintMode: tap/holda/click/hold). A가 Shift, Enter라서 기본은 없음."),
    ("Right trigger (shoot on foot, throttle up in aircraft).", "오른쪽 트리거 (도보 사격, 항공기 출력 증가)."),
    ("Left trigger (aim on foot, throttle down in aircraft).", "왼쪽 트리거 (도보 조준, 항공기 출력 감소)."),
    ("Xbox A button: sprint/run, swim faster, confirm in menus (Shift + Enter by default).", "Xbox A 버튼: 달리기, 빠른 수영, 메뉴 확인 (기본 Shift + Enter)."),
    ("Xbox B button (reload, cancel/back).", "Xbox B 버튼 (재장전, 취소/뒤로)."),
    ("Xbox X button (jump, climb, boat jump, Auto Drive, Camera 1/2/3 on Hold Down, drive-by weapon switch).", "Xbox X 버튼 (점프, 오르기, 보트 점프, 자동 운전, 길게 눌러 카메라 1/2/3, 드라이브 바이 무기 전환)."),
    ("Xbox Y button.", "Xbox Y 버튼."),
    ("Xbox Left Bumper.", "Xbox 왼쪽 범퍼."),
    ("Xbox Right Bumper.", "Xbox 오른쪽 범퍼."),
    ("Xbox Left Stick click (crouch on foot, horn in vehicles, gear in aircraft).", "Xbox 왼쪽 스틱 누르기 (도보 웅크리기, 차량 경적, 항공기 랜딩 기어)."),
    ("Xbox Right Stick click.", "Xbox 오른쪽 스틱 누르기."),
    ("1-button LS + RS press simultaneously.", "LS + RS 동시 누르기를 버튼 하나로."),
    ("Open pause menu.", "일시정지 메뉴 열기."),
    ("Cycle camera distance or open map in aircraft.", "카메라 거리 전환, 항공기에서는 지도 열기."),
    ("D-Pad Up / Cellphone.", "방향키 위 / 휴대폰."),
    ("D-Pad Down / Quick Navigation.", "방향키 아래 / 빠른 탐색."),
    ("D-Pad Left / Vehicle Menu.", "방향키 왼쪽 / 차량 메뉴."),
    ("D-Pad Right / Context Interact / Partner Menu.", "방향키 오른쪽 / 상황별 상호작용 / 파트너 메뉴."),
    ("Land-vehicle handbrake when KeyboardDriving=1 (boats keep Space=X to jump).", "KeyboardDriving=1일 때 지상 차량 핸드브레이크 (보트는 Space=X 점프 유지)."),
    ("Yaw left in aircraft when KeyboardDriving=1 (Space fires RB when Q is yaw).", "KeyboardDriving=1일 때 항공기 왼쪽 요 (Q가 요일 때 Space가 RB 사격)."),
    ("Yaw right in aircraft when KeyboardDriving=1 (default E; Delete disables).", "KeyboardDriving=1일 때 항공기 오른쪽 요 (기본 E, Delete로 해제)."),
    ("Native PC headlights toggle in cars without ducking (requires NativeActions=1).", "웅크리지 않고 차량 전조등 켜고 끄기 (NativeActions=1 필요)."),
    ("Native PC quick-throw while aiming and detonate explosives (requires NativeActions=1).", "조준 중 빠른 투척과 폭발물 기폭 (NativeActions=1 필요)."),
    ("Native PC camera shoulder swap while aiming on foot without jumping (requires NativeActions=1).", "도보 조준 중 점프 없이 카메라 어깨 전환 (NativeActions=1 필요)."),
    ("Native PC underwater dive key while swimming (requires NativeActions=1).", "수영 중 잠수 키 (NativeActions=1 필요)."),
    ("Native PC car/boat drive-by aim without braking or opening Weapon Wheel (requires NativeActions=1).", "브레이크나 무기 휠 없이 차량/보트 드라이브 바이 조준 (NativeActions=1 필요)."),
    ("Hold under NativeAim=1 for a steady 360-degree Right Stick with mouse (hotwiring/lockpicking/fishing).", "NativeAim=1에서 누르고 있으면 마우스로 360도 오른쪽 스틱 (배선 연결/자물쇠 따기/낚시)."),
    ("Keyboard Right Stick up fallback (hotwiring/lockpicking; yields W/S back to Left Stick in vehicles).", "키보드 오른쪽 스틱 위 (배선 연결/자물쇠 따기, 차량에서는 W/S를 왼쪽 스틱에 돌려줌)."),
    ("Keyboard Right Stick down fallback (hotwiring/lockpicking).", "키보드 오른쪽 스틱 아래 (배선 연결/자물쇠 따기)."),
    ("Keyboard Right Stick left fallback (hotwiring/lockpicking).", "키보드 오른쪽 스틱 왼쪽 (배선 연결/자물쇠 따기)."),
    ("Keyboard Right Stick right fallback (hotwiring/lockpicking).", "키보드 오른쪽 스틱 오른쪽 (배선 연결/자물쇠 따기)."),
    ("Settings", "설정"),
    ("Picture", "화면"),
    ("Untested", "미검증"),
    ("Controls", "조작"),
    ("now", "즉시"),
    ("now, resets", "즉시, 리셋"),
    ("next start", "다음 실행"),
    ("environment", "환경 변수"),
    ("rebind", "키 변경"),
    ("listening", "입력 대기"),
    ("press Enter", "Enter 누르기"),
    ("[ Press key... ]", "[ 키를 누르세요... ]"),
    ("Rebind cancelled.", "키 변경 취소됨."),
    ("Read in the title's code.", "게임 코드에서 효과를 확인한 설정."),
    ("Read by the title; their effect on this host is not known.", "게임이 읽지만 이 환경에서 효과는 확인되지 않은 설정."),
    ("No hooks for this build: the title's settings are not changed.", "이 빌드용 후킹 없음: 게임 설정이 바뀌지 않음."),
    ("Up/Down move   Left/Right page   A/Enter change   B/Esc close   F10 hide", "위/아래 이동   좌/우 페이지   A/Enter 변경   B/Esc 닫기   F10 숨김"),
    ("Left/Right choose   A/Enter set   B/Esc cancel", "좌/우 선택   A/Enter 적용   B/Esc 취소"),
    ("Up/Down move  Left/Right tab  Enter edit/rebind  Esc close  F10 hide", "위/아래 이동  좌/우 탭  Enter 변경/키 지정  Esc 닫기  F10 숨김"),
    ("Press key or Mouse1-5   Esc cancel   Delete clear", "키 또는 Mouse1-5 누르기   Esc 취소   Delete 해제"),
    ("Aim sensitivity", "조준 감도"),
    ("1:1 native mouse sensitivity (rad/count). Hotkeys: [ / ] adjust live.", "1:1 네이티브 마우스 감도 (rad/count). 단축키 [ / ]로 즉시 조절."),
    ("Stick sensitivity", "스틱 감도"),
    ("Mouse-to-right-stick speed (used on weapon wheel and Alt RightStickMouse).", "마우스를 오른쪽 스틱으로 바꿀 때 속도 (무기 휠, Alt RightStickMouse)."),
    ("Invert Y", "Y축 반전"),
    ("Invert vertical 1:1 mouse aiming.", "1:1 마우스 조준의 상하 반전."),
    ("Sprint mode", "달리기 방식"),
    ("Optional Auto-Sprint mode: tap (auto-tap A), holda (hold A), click/hold (LS for Standard FPS).", "자동 달리기 방식: tap (A 자동 연타), holda (A 누르고 있기), click/hold (일반 FPS식 LS)."),
    ("Keyboard driving", "키보드 운전"),
    ("W/S gas/brake, Shift/Ctrl lean, Space handbrake (boats keep jump), Q/E aircraft yaw. F5 toggles.", "W/S 가속/브레이크, Shift/Ctrl 기울이기, Space 핸드브레이크 (보트는 점프), Q/E 항공기 요. F5로 전환."),
    ("Vehicle auto-center", "차량 카메라 자동 정렬"),
    ("Vehicle follow camera: auto (1.5s mouse hold), off (never), or on (stock). F8 cycles live.", "차량 추적 카메라: 자동 (마우스 멈춘 뒤 1.5초), 끔 (안 함), 켬 (원래대로). F8로 즉시 전환."),
    ("Native PC actions", "PC 전용 동작"),
    ("Surgical GTA VI native controls: wheel weapon switch, H headlights, G quick-throw, X shoulder, Ctrl dive, RMB car aim.", "GTA VI 전용 PC 조작: 휠 무기 전환, H 전조등, G 빠른 투척, X 어깨 전환, Ctrl 잠수, 우클릭 차량 조준."),
    ("Wheel weapon switch", "휠로 무기 전환"),
    ("Scroll wheel cycles weapons on foot and items inside Weapon Wheel (Map zoom and Menus unaffected).", "마우스 휠로 도보 무기와 무기 휠 안 항목 전환 (지도 확대와 메뉴는 그대로)."),
    ("Button prompts", "버튼 아이콘"),
    ("On-screen icon style: auto (PC key caps with bindings.ini), keys, xbox, or playstation.", "화면 버튼 아이콘: 자동 (bindings.ini 키보드 키), 키보드, xbox, playstation."),
    ("Reset controls to defaults", "조작 설정 초기화"),
    ("Restore all default Mouse & Keyboard settings and bindings in bindings.ini.", "bindings.ini의 마우스/키보드 설정과 키 지정을 모두 기본값으로 되돌림."),
    ("Live Mouse & Keyboard (set in-game Controls preset to Classic).", "마우스/키보드 실시간 설정 (게임 조작 프리셋을 Classic으로)."),
    ("Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.", "지정할 키보드 키나 Mouse1..Mouse5를 누르세요. Esc 취소, Delete 해제."),
    ("Applies immediately and saves to bindings.ini. Hotkeys: F5 on-foot, F6 cursor, F8 auto-center, [/] sens.", "즉시 적용되고 bindings.ini에 저장됨. 단축키: F5 도보 고정, F6 커서, F8 자동 정렬, [/] 감도."),
    ("Inactive: Mouse & Keyboard disabled (LARP_MNK=0, Enabled=0, or invalid bindings.ini).", "비활성: 마우스/키보드 꺼짐 (LARP_MNK=0, Enabled=0, 또는 bindings.ini 오류)."),
    ("Mouse & Keyboard inactive (check Enabled=1 or bindings.ini syntax).", "마우스/키보드 비활성 (Enabled=1 또는 bindings.ini 문법 확인)."),
    ("Takes effect at once.", "즉시 적용됨."),
    ("Takes effect at once: the title makes its renderer's resources again.", "즉시 적용됨: 게임이 렌더러 리소스를 다시 만듦."),
];

fn map() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| TABLE.iter().copied().collect())
}

fn exact(text: &str) -> Option<String> {
    map().get(text).map(|k| (*k).to_owned())
}

/// Korean for `text` when the table has it, else `text` unchanged.
pub fn tr(text: &str) -> String {
    tr_opt(text).unwrap_or_else(|| text.to_owned())
}

fn strip<'a>(text: &'a str, head: &str, tail: &str) -> Option<&'a str> {
    if text.len() < head.len() + tail.len() {
        return None;
    }
    text.strip_prefix(head)?.strip_suffix(tail)
}

fn tr_opt(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    if let Some(k) = exact(text) {
        return Some(k);
    }
    // Already Korean (a line of a wrapped translation): leave it.
    if text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c)) {
        return None;
    }
    // " Picture " / "[Picture]" (the title bar's pages), "< value >" (a value being chosen).
    if let Some(mid) = strip(text, "[", "]").filter(|m| !m.starts_with(' ')) {
        return exact(mid).map(|k| format!("[{k}]"));
    }
    if let Some(mid) = strip(text, "< ", " >") {
        return tr_opt(mid).map(|k| format!("< {k} >"));
    }
    if text.len() > 2 && text.starts_with(' ') && text.ends_with(' ') {
        return exact(text.trim()).map(|k| format!(" {k} "));
    }
    if let Some(mid) = strip(text, "default (", ")") {
        return Some(format!("기본값 ({})", tr(mid)));
    }
    if let Some(mid) = strip(text, "title (", ")") {
        return Some(format!("게임 값 ({mid})"));
    }
    if let Some(mid) = strip(text, "Takes effect at the next start (", ").") {
        return Some(format!("다음 실행 때 적용됨 ({}).", tr(mid)));
    }
    if let Some(mid) = strip(text, "This run: ", ".") {
        return Some(format!("이번 실행: {}.", tr(mid)));
    }
    if let Some(mid) = strip(text, "Fixed by ", " in the environment; the file's value is not used.") {
        return Some(format!("환경 변수 {mid}(으)로 고정됨, 파일 값은 쓰이지 않음."));
    }
    if let Some(mid) = strip(text, "Fixed by ", " in the environment: not changed here.") {
        return Some(format!("환경 변수 {mid}(으)로 고정됨: 여기서 바꿀 수 없음."));
    }
    if let Some(mid) = strip(text, "Default: ", ". Applies immediately and saves to bindings.ini.") {
        return Some(format!("기본값: {mid}. 즉시 적용되고 bindings.ini에 저장됨."));
    }
    if let Some(mid) = text.strip_prefix("File: ") {
        return Some(format!("파일: {mid}"));
    }
    if let Some(mid) = strip(text, "Reset controls to defaults (", ").") {
        return Some(format!("조작 설정을 기본값으로 초기화함 ({mid})."));
    }
    if let Some(mid) = strip(text, "Could not reset bindings.ini (", ").") {
        return Some(format!("bindings.ini 초기화 실패 ({mid})."));
    }
    if let Some(mid) = strip(text, "Could not save bindings.ini (", ").") {
        return Some(format!("bindings.ini 저장 실패 ({mid})."));
    }
    if let Some(mid) = strip(text, "Cleared ", ").") {
        if let Some((label, file)) = mid.rsplit_once(" (saved ") {
            return Some(format!("{} 해제됨 ({file}에 저장).", tr(label)));
        }
        if let Some((label, err)) = mid.rsplit_once(", could not save (") {
            return Some(format!("{} 해제됨, 저장 실패 ({err}).", tr(label)));
        }
    }
    if let Some(mid) = strip(text, "Bound ", ").") {
        if let Some((pair, file)) = mid.rsplit_once(" (") {
            if let Some((label, key)) = pair.rsplit_once(" -> ") {
                return Some(format!("{} -> {key} 지정됨 ({file}).", tr(label)));
            }
        }
    }
    if let Some(mid) = strip(text, "Could not bind ", ").") {
        if let Some((pair, err)) = mid.rsplit_once(" (") {
            if let Some((label, key)) = pair.rsplit_once(" -> ") {
                return Some(format!("{} -> {key} 지정 실패 ({err}).", tr(label)));
            }
        }
    }
    if let Some(mid) = strip(text, "Prompts -> ", ")") {
        if let Some((mode, file)) = mid.split_once(" (next start, ") {
            return Some(format!("버튼 아이콘 -> {} (다음 실행, {file})", tr(mode)));
        }
    }
    if let Some(mid) = strip(text, "Default (", ")") {
        return Some(format!("기본값 ({})", tr(mid)));
    }
    if let Some(mid) = strip(text, "Auto (", ")") {
        return Some(format!("자동 ({})", tr(mid)));
    }
    if let Some(mid) = text.strip_prefix("This run: ") {
        let mid = mid.strip_suffix('.').unwrap_or(mid);
        return Some(format!("이번 실행: {}", tr(mid)));
    }
    if let Some(i) = text.find(" The environment variable ") {
        if let Some(var) = text[i..].strip_prefix(" The environment variable ").and_then(|r| r.strip_suffix(" fixes this value.")) {
            return Some(format!("{} 환경 변수 {var}이(가) 이 값을 고정합니다.", tr(&text[..i])));
        }
    }
    if let Some(mid) = text.strip_suffix(" saved.") {
        return Some(format!("{} 저장됨.", tr(mid)));
    }
    if let Some(name) = text.strip_suffix(" needs an NVIDIA RTX GPU.") {
        return Some(format!("{name}은(는) NVIDIA RTX GPU가 필요합니다."));
    }
    if let Some(name) = text.strip_suffix(" loads only when the game starts. Restart the game to use it.") {
        return Some(format!("{name}은(는) 게임을 시작할 때만 불러옵니다. 쓰려면 게임을 다시 시작하세요."));
    }
    if let Some(name) = text.strip_suffix(" stopped after repeated errors. Restart the game to try it again.") {
        return Some(format!("{name}이(가) 오류가 반복되어 멈췄습니다. 게임을 다시 시작해 보세요."));
    }
    if let Some(name) = text.strip_suffix(" frame generation is not installed. Install it under System in the launcher, then restart the game.") {
        return Some(format!("{name} 프레임 생성이 설치되지 않았습니다. 런처의 System에서 설치한 뒤 게임을 다시 시작하세요."));
    }
    if let Some(about) = text.strip_suffix("Click the key, then press the new one. Esc cancels.") {
        let about = about.trim_end();
        let head = if about.is_empty() { String::new() } else { format!("{} ", tr(about)) };
        return Some(format!("{head}키를 클릭한 뒤 새 키를 누르세요. Esc로 취소합니다."));
    }
    if let Some(most) = strip(text, "", "x maximum").filter(|m| m.chars().all(|c| c.is_ascii_digit())) {
        return Some(format!("최대 {most}x"));
    }
    None
}

/// `view` with its words in Korean, for drawing and for what lies under
/// the pointer (both measure the same text).
pub fn view(view: &crate::settings::SettingsView) -> crate::settings::SettingsView {
    use crate::settings::{Control, Row};
    let mut v = view.clone();
    for tab in &mut v.tabs {
        *tab = tr(tab);
    }
    for row in &mut v.rows {
        match row {
            Row::Heading { title, note, .. } => {
                *title = tr(title);
                if let Some(note) = note {
                    *note = tr(note);
                }
            }
            Row::Setting(setting) => {
                setting.label = tr(&setting.label);
                if let Some(tag) = &mut setting.tag {
                    tag.text = tr(&tag.text);
                }
                match &mut setting.control {
                    Control::Stepper { value, .. } | Control::Slider { value, .. } => *value = tr(value),
                    Control::Key { text, .. } | Control::Button(text) | Control::Fixed(text) => *text = tr(text),
                    Control::Switch(_) => {}
                }
            }
        }
    }
    v.info.title = tr(&v.info.title);
    if let Some(notice) = &mut v.info.notice {
        *notice = tr(notice);
    }
    v.info.about = tr(&v.info.about);
    for (name, value) in &mut v.info.facts {
        *name = tr(name);
        *value = tr(value);
    }
    if let Some(status) = &mut v.status {
        status.text = tr(&status.text);
    }
    for hint in &mut v.hints {
        hint.action = tr(&hint.action);
    }
    v
}
