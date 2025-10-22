import type { CrosswordPuzzle } from '../types/crossword'

export const samplePuzzles: CrosswordPuzzle[] = [
  {
    id: 'test-01',
    title: 'どうさテスト',
    language: 'ja',
    size: { width: 3, height: 3 },
    grid: [
      // 行0
      [
        { letter: 'サ', isBlocked: false, number: 1 },
        { letter: 'ク', isBlocked: false },
        { letter: 'ラ', isBlocked: false, number: 2 },
      ],
      // 行1
      [
        { letter: 'ク', isBlocked: false },
        { isBlocked: true },
        { letter: 'ク', isBlocked: false },
      ],
      // 行2
      [
        { isBlocked: true },
        { letter: 'シ', isBlocked: false, number: 4 },
        { letter: 'ダ', isBlocked: false },
      ]
    ],
    clues: {
      across: [
        {
          number: 1,
          text: '春に咲く花の代表格',
          answer: 'サクラ',
          startPosition: { x: 0, y: 0 },
          length: 3,
          direction: 'across',
          additionalHint: {
            type: 'text',
            content: 'テキストです'.repeat(20),
            title: 'テキストのみ',
          },
        },
        {
          number: 4,
          text: '植物の分類の一つ',
          answer: 'シダ',
          startPosition: { x: 2, y: 1 },
          length: 2,
          direction: 'across',
          additionalHint: {
            type: 'audio',
            content: 'https://storage.googleapis.com/post_yourein_net/media/482ef972-7f9c-4a79-81a3-6cfc0372c428.mp3',
            title: '音声です',
            description: '注釈です'.repeat(20),
          }
        },
      ],
      down: [
        {
          number: 1,
          text: '土地や区画を分けるために置くもの',
          answer: 'サク',
          startPosition: { x: 0, y: 0 },
          length: 2,
          direction: 'down',
          additionalHint: {
            type: 'video',
            content: 'https://storage.googleapis.com/post_yourein_net/media/afc7a88a-589d-4455-a8d8-8203eba89458.mp4',
            title: '動画',
            description: '動画の注釈です'.repeat(20),
          }
        },
        {
          number: 2,
          text: '砂漠地帯で見られる生き物',
          answer: 'ラクダ',
          startPosition: { x: 2, y: 0 },
          length: 3,
          direction: 'down',
          additionalHint: {
            type: 'image',
            content: 'https://firebasestorage.googleapis.com/v0/b/kdatabase-1088a.appspot.com/o/waifulabs03.png?alt=media',
            title: '写真',
            description: '写真の注釈です'.repeat(20),
          },
        }
      ],
    },
  },
  {
    id: 'sample-02',
    title: 'サンプルパズル2',
    language: 'ja',
    size: { width: 7, height: 7 },
    grid: [
      // 行0
      [
        { letter: 'コ', isBlocked: false, number: 1 },
        { letter: 'ン', isBlocked: false },
        { letter: 'ピ', isBlocked: false },
        { letter: 'ュ', isBlocked: false },
        { letter: 'ー', isBlocked: false },
        { letter: 'タ', isBlocked: false },
        { isBlocked: true },
      ],
      // 行1
      [
        { letter: 'ー', isBlocked: false },
        { isBlocked: true },
        { letter: 'ア', isBlocked: false, number: 2 },
        { isBlocked: true },
        { letter: 'キ', isBlocked: false, number: 3 },
        { letter: 'ー', isBlocked: false },
        { isBlocked: true },
      ],
      // 行2
      [
        { letter: 'ヒ', isBlocked: false, number: 4 },
        { letter: 'ー', isBlocked: false },
        { letter: 'プ', isBlocked: false },
        { letter: 'リ', isBlocked: false },
        { letter: 'ボ', isBlocked: false },
        { letter: 'ー', isBlocked: false },
        { letter: 'ド', isBlocked: false },
      ],
      // 行3
      [
        { isBlocked: true },
        { letter: 'ク', isBlocked: false, number: 5 },
        { letter: 'ツ', isBlocked: false },
        { isBlocked: true },
        { isBlocked: true },
        { letter: 'サ', isBlocked: false, number: 6 },
        { isBlocked: true },
      ],
      // 行4
      [
        { letter: 'テ', isBlocked: false, number: 7 },
        { letter: 'レ', isBlocked: false },
        { letter: 'ビ', isBlocked: false },
        { isBlocked: true },
        { letter: 'ゲ', isBlocked: false, number: 8 },
        { letter: 'ー', isBlocked: false },
        { letter: 'ム', isBlocked: false },
      ],
      // 行5
      [
        { isBlocked: true },
        { letter: 'モ', isBlocked: false, number: 9 },
        { isBlocked: true },
        { letter: 'デ', isBlocked: false, number: 10 },
        { letter: 'ン', isBlocked: false },
        { letter: 'ワ', isBlocked: false },
        { isBlocked: true },
      ],
      // 行6
      [
        { letter: 'ウ', isBlocked: false, number: 11 },
        { letter: 'ィ', isBlocked: false },
        { letter: 'ン', isBlocked: false },
        { letter: 'ド', isBlocked: false },
        { letter: 'ウ', isBlocked: false },
        { isBlocked: true },
        { isBlocked: true },
      ],
    ],
    clues: {
      across: [
        {
          number: 1,
          text: '電子計算機。プログラムを実行する機械',
          answer: 'コンピュータ',
          startPosition: { x: 0, y: 0 },
          length: 6,
          direction: 'across',
          additionalHint: {
            type: 'video',
            content: 'https://example.com/videos/computer-history.mp4',
            title: 'コンピュータの歴史',
            description: 'コンピュータの発展の歴史を紹介する動画です。初期の真空管式から現代のスマートフォンまでの進歩をわかりやすく解説しています。',
          },
        },
        {
          number: 3,
          text: '鍵盤楽器。ピアノより小さい',
          answer: 'キー',
          startPosition: { x: 4, y: 1 },
          length: 2,
          direction: 'across',
        },
        {
          number: 4,
          text: '入力装置。キーボードより簡単',
          answer: 'ヒープリボード',
          startPosition: { x: 0, y: 2 },
          length: 7,
          direction: 'across',
        },
        {
          number: 5,
          text: '履き物。スニーカーなど',
          answer: 'クツ',
          startPosition: { x: 1, y: 3 },
          length: 2,
          direction: 'across',
        },
        {
          number: 7,
          text: '映像を見る機械',
          answer: 'テレビ',
          startPosition: { x: 0, y: 4 },
          length: 3,
          direction: 'across',
        },
        {
          number: 8,
          text: '遊びの一種。ビデオ○○○',
          answer: 'ゲーム',
          startPosition: { x: 4, y: 4 },
          length: 3,
          direction: 'across',
          additionalHint: {
            type: 'text',
            content: '1970年代から始まったビデオゲームは、今や世界最大のエンターテインメント産業の一つです。RPG、アクション、パズルなど様々なジャンルがあります。eスポーツとしても盛り上がりを見せています。',
            title: 'ビデオゲームの世界',
          },
        },
        {
          number: 10,
          text: '電話回線。インターネット接続に必要',
          answer: 'デンワ',
          startPosition: { x: 3, y: 5 },
          length: 3,
          direction: 'across',
        },
        {
          number: 11,
          text: 'OSの一種。Microsoftの製品',
          answer: 'ウィンドウ',
          startPosition: { x: 0, y: 6 },
          length: 5,
          direction: 'across',
        },
      ],
      down: [
        {
          number: 1,
          text: 'コーヒーと一緒に飲む',
          answer: 'コーヒー',
          startPosition: { x: 0, y: 0 },
          length: 4,
          direction: 'down',
        },
        {
          number: 2,
          text: 'ソフトウェア。プログラムのこと',
          answer: 'アプリ',
          startPosition: { x: 2, y: 1 },
          length: 2,
          direction: 'down',
        },
        {
          number: 4,
          text: 'プログラミング言語。Webで使われる',
          answer: 'ヒープ',
          startPosition: { x: 0, y: 2 },
          length: 2,
          direction: 'down',
        },
        {
          number: 6,
          text: '調味料。料理に使う',
          answer: 'サトウ',
          startPosition: { x: 5, y: 3 },
          length: 2,
          direction: 'down',
        },
        {
          number: 9,
          text: '文字。アルファベットなど',
          answer: 'モジ',
          startPosition: { x: 1, y: 5 },
          length: 2,
          direction: 'down',
        },
      ],
    },
  },
]

// パズルIDからパズルを取得
export const getPuzzleById = (id: string): CrosswordPuzzle | undefined => {
  return samplePuzzles.find((puzzle) => puzzle.id === id)
}

// すべてのパズルを取得
export const getAllPuzzles = (): CrosswordPuzzle[] => {
  return samplePuzzles
}
