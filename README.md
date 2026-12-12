# VODKA 한글 F10 메뉴 빌드

[VODKA](https://github.com/skuza-oss/vodka)의 인게임 F10 설정 메뉴를 한국어로 표시하는 `vodka_ko_core.exe`를
GitHub Actions로 빌드하는 저장소입니다. 원본 VODKA 소스는 빌드할 때마다 공식 저장소에서 받습니다.

- `patch/apply_ko.py` : 원본 소스에 한글 패치를 적용 (줄 번호가 아니라 코드 내용으로 위치를 찾음)
- `patch/ko.rs` : 번역표와 한글 글꼴 처리
- `patch/ko_glyphs.bin` : 메뉴에 쓰이는 한글 글자 비트맵 (Noto Sans CJK KR Bold, SIL OFL)
- `.github/workflows/build-ko.yml` : Actions 탭에서 Run workflow를 누르면 VODKA 최신 정식 릴리즈(또는 입력한 버전)를 빌드해 이 저장소의 릴리즈(`ko-v버전`)로 올림

번역표에 없는 문구(새 버전에서 추가된 문구 등)는 영어 그대로 표시됩니다.
