# Simple Wave Cutter

A minimal native Windows 11 application written in Rust. The time field uses `HH:MM:SS.PPPP`; `PPPP` represents ten-thousandths of a second. For example, `00:01:00.0000` is one minute.

## Modes

- **Duration** removes the specified amount from the end. Its default is `00:00:05.0000`.
- **End Time** sets the output's final duration. It is selected by default and starts at `00:03:00.0000`.
- Switching modes preserves each mode's last entered value.

## Audio handling

- WAV: uncompressed PCM and IEEE float WAV are supported, including extensible PCM/float WAV. The retained sample bytes are copied unchanged. The RIFF/data sizes and a `fact` sample count, when present, are updated.
- MP3: MPEG Layer III frames are copied without decoding or re-encoding. Duration mode rounds the cut up to a whole frame. End Time mode uses LAME gapless metadata to match the requested duration when available; otherwise it selects the nearest whole frame, which can differ by up to half a frame. Xing/VBRI duration fields are updated when present.
- Other WAV codecs, free-format MP3, malformed files, and files with unsupported metadata layouts are rejected with a specific error.

MP3 does not have a PCM bit depth. For MP3, the retained encoded frames and their per-frame bitrate fields are preserved; the file's average bitrate can naturally change after frames are removed.

The prebuilt x64 Windows executable is included as `SimpleWaveCutter.exe`.

## Build

Build on Windows with the Rust MSVC toolchain:

```powershell
cargo build --release
```

The executable is `target\release\simple-wave-cutter.exe`.

## Notice

You will need Microsoft's x64 Visual C++ Redistributable.

Also, since this EXE file is not digitally signed, Windows may display a warning about the publisher after you download it.

This work is AI slop. The creator and all related parties accept no responsibility for any use.

## License

CC0 1.0 Universal (Public Domain Dedication). See [LICENSE](LICENSE).

---

## 日本語

Windows 11向けの、Rust製のシンプルな音声カッターです。時間は `HH:MM:SS.PPPP` 形式で入力します。`PPPP` は秒の1万分の1単位です。例：`00:01:00.0000` は1分です。

### モード

- **Duration**：指定した時間を末尾からカットします。初期値は `00:00:05.0000` です。
- **End Time**：出力の終了時間を指定します。初期選択されており、初期値は `00:03:00.0000` です。
- モードを切り替えても、それぞれの入力値を保持します。

### 音声処理

- WAV：非圧縮PCMおよびIEEE floatに対応します。残すサンプルデータはそのままコピーし、RIFF/dataサイズや存在する場合の`fact`サンプル数を更新します。
- MP3：MPEG Layer IIIフレームをデコード・再エンコードせずにコピーします。Durationでは指定時間以上となるフレーム数を末尾から削ります。End TimeではLAMEギャップレス情報があれば指定時間に合わせ、なければ最も近いフレーム位置を選ぶため、最大で半フレーム分ずれる場合があります。存在する場合はXing/VBRIの時間情報を更新します。
- その他のWAVコーデック、free-format MP3、破損ファイル、未対応のメタデータ構成は、具体的なエラーを表示して処理を中止します。

MP3にはPCMのbit depthはありません。MP3では残す各フレームとフレームごとのビットレートを維持します。フレームを削ると、ファイル全体の平均ビットレートは変わる場合があります。

x64 Windows用のビルド済み実行ファイル `SimpleWaveCutter.exe` を同梱しています。

### ビルド

Windows上でRust MSVCツールチェーンを使い、次のコマンドでビルドします。

```powershell
cargo build --release
```

実行ファイルは `target\release\simple-wave-cutter.exe` に生成されます。

### 注意書き

Microsoftのx64 Visual C++ Redistributableが必要です。

また、このexeは署名されていないため、ダウンロード後にWindowsが発行元の警告を表示する場合があります。

本作品はAIスロップです。ご利用に際して製作者および関係者は一切の責任を負いません。

### ライセンス

CC0 1.0 Universal（パブリックドメイン提供）。詳細は [LICENSE](LICENSE) を参照してください。

