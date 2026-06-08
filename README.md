# 山﨑 (k-yamazaki) の卒業研究

## crossword_generator

クロスワード生成機本体です。[ryusuke920](https://github.com/fun-imlab/ryusuke920) で実装されたC++のクロスワード生成機のRust実装です。

## docs

ドキュメントをまとめたフォルダです。引き継ぎ用

## original

[ryusuke920](https://github.com/fun-imlab/ryusuke920) のクロスワード生成機をそのまま持ってきたりした実験用フォルダです。参照不要。

## pdf-text-extractor

文章の抽出/整形を行うライブラリです。pdf-text-extractorと書いてあるけど実際にはpdf以外もここで抽出している。

## report-*

midが中間報告書。ba-thesisが卒論。

## server

クロスワードパズルのバックエンド実装です。  

- crossword_generator
- pdf-text-extractor

に直接依存しているのと、word_analyzerにWebAPI経由で依存しています。  

word_analyzerにWebAPI経由で依存するため、ダミー実装を噛ませることも可能。やってはいない。

## webcrossword

クロスワードパズルのフロントエンド実装です。React + Vite  
serverにWebAPI経由で依存しています。

## word_analyzer

形態素解析機です。WebAPI経由で形態素解析機能を提供するのでserverと一緒に立ち上げておく必要がある。  
わざわざこれを分けてある理由は、ほとんど変更が入らない機能のはずなのに、serverをデバッグなりで起動する際に毎回辞書をロードする時間が発生することを避けるため。