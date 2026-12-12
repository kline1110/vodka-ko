//! Korean patch for the overlay (F10 menu): a table from the menu's English
//! text to Korean, a few patterns for texts put together at run time, and
//! Hangul glyphs that take two columns each. Text with no entry is drawn
//! as it was (English), so new texts of a later version keep working.
//!
//! Added by the Korean patch (apply_ko.py); not part of upstream VODKA.

use std::collections::HashMap;
use std::sync::OnceLock;

/// English (as the menu builds it) -> Korean.
static TABLE: &[(&str, &str)] = &[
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
    if text.is_empty() || !text.is_ascii() {
        return None;
    }
    if let Some(k) = exact(text) {
        return Some(k);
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
    None
}

/// Whether `c` is drawn two columns wide (a Hangul syllable).
pub fn wide(c: char) -> bool {
    ('\u{AC00}'..='\u{D7A3}').contains(&c)
}

/// Columns `text` takes.
pub fn width(text: &str) -> usize {
    text.chars().map(|c| if wide(c) { 2 } else { 1 }).sum()
}

/// The glyphs: a count, the code points (sorted), then for each a bitmap of
/// `GW` x `GH` bits, rows top to bottom, `ROW` bytes a row, bit 7 leftmost.
static GLYPHS: &[u8] = include_bytes!("ko_glyphs.bin");
/// Glyph pixels per pixel of the panel before scaling.
const R: usize = 3;
/// Two cells less a pixel of space on either side, by a little more than
/// the cell's height: the box starts `RISE` above the Latin glyphs' top.
pub const BOX_W: u32 = 22;
pub const BOX_H: u32 = 22;
pub const RISE: u32 = 2;
const GW: usize = BOX_W as usize * R;
const GH: usize = BOX_H as usize * R;
const ROW: usize = GW.div_ceil(8);

fn bitmap(c: char) -> Option<&'static [u8]> {
    let count = u32::from_le_bytes(GLYPHS.get(0..4)?.try_into().ok()?) as usize;
    let codes = GLYPHS.get(4..4 + count * 4)?;
    let code = c as u32;
    let (mut lo, mut hi) = (0usize, count);
    while lo < hi {
        let mid = (lo + hi) / 2;
        let at = u32::from_le_bytes(codes[mid * 4..mid * 4 + 4].try_into().ok()?);
        if at == code {
            let start = 4 + count * 4 + mid * ROW * GH;
            return GLYPHS.get(start..start + ROW * GH);
        } else if at < code {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

/// Lays the glyph of `c` over `pixels` (`width` a row) in the box from
/// (`x0`, `y0`) to (`x1`, `y1`), `k` the picture's pixels for one of the
/// panel's before scaling. A syllable with no glyph is drawn as a box.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(c: char, pixels: &mut [[u8; 3]], width: u32, x0: u32, y0: u32, x1: u32, y1: u32, k: f32, colour: [u8; 3]) {
    let bits = bitmap(c);
    let set = |gx: usize, gy: usize| -> bool {
        match bits {
            Some(b) => b[gy * ROW + (gx >> 3)] & (0x80 >> (gx & 7)) != 0,
            None => {
                let (bx0, bx1, by0, by1) = (3 * R, GW - 3 * R, R, GH - 3 * R);
                (gx >= bx0 && gx < bx1 && gy >= by0 && gy < by1)
                    && (gx < bx0 + R || gx >= bx1 - R || gy < by0 + R || gy >= by1 - R)
            }
        }
    };
    // The picture's pixels for one of the glyph's.
    let kk = k / R as f32;
    for y in y0..y1 {
        let (v0, v1) = ((y - y0) as f32 / kk, (y + 1 - y0) as f32 / kk);
        for x in x0..x1 {
            let (u0, u1) = ((x - x0) as f32 / kk, (x + 1 - x0) as f32 / kk);
            let mut cover = 0.0f32;
            for gy in (v0 as usize)..GH.min(v1.ceil() as usize) {
                let tall = v1.min(gy as f32 + 1.0) - v0.max(gy as f32);
                for gx in (u0 as usize)..GW.min(u1.ceil() as usize) {
                    if set(gx, gy) {
                        cover += tall * (u1.min(gx as f32 + 1.0) - u0.max(gx as f32));
                    }
                }
            }
            let cover = (cover / ((u1 - u0) * (v1 - v0))).clamp(0.0, 1.0);
            if cover > 0.0 {
                let at = (y * width + x) as usize;
                if let Some(under) = pixels.get(at).copied() {
                    pixels[at] = std::array::from_fn(|n| {
                        (f32::from(under[n]) + (f32::from(colour[n]) - f32::from(under[n])) * cover).round() as u8
                    });
                }
            }
        }
    }
}
