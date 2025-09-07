# PDF Translator

## 簡介

一個將英文PDF翻譯成中文的工具。用來輔助看老師的ppt。

調用macOS 26的本地翻譯API和模型、故只能在macOS 26及以上運行。

## 使用
如果使用XCode 26 beta，需要
```
sudo xcode-select -s /Applications/Xcode-beta.app/Contents/Developer
```
在macOS 26中下載翻譯模型：
![](pics/image0.png)
執行：
```
cargo build --release
./pdf-translator /Path/To/your/PDF.pdf
```
會在當前目錄下生成翻譯後的PDF。

## 效果
![](pics/image1.png)
