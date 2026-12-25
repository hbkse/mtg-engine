# Values in words: filters, target specs, costs, abilities, effects,
# counters, zones, mana. 修飾語は名詞（{ $noun }）の前に置く。

## Lists.

list-and = { $first }と{ $last }
list-or = { $first }か{ $last }
list-and-or = { $first }や{ $last }
list-sep = { $first }、{ $rest }
list-or-serial = { $first }、または{ $last }
list-nothing = なし

## Card types.

type-artifact = アーティファクト
type-battle = バトル
type-creature = クリーチャー
type-enchantment = エンチャント
type-instant = インスタント
type-dungeon = ダンジョン
type-kindred = 同族
type-land = 土地
type-planeswalker = プレインズウォーカー
type-sorcery = ソーサリー

## Supertypes.

supertype-basic = 基本
supertype-legendary = 伝説の
supertype-world = ワールド
supertype-snow = 氷雪

## Colors and mana types.

color-white = 白
color-blue = 青
color-black = 黒
color-red = 赤
color-green = 緑
color-colorless = 無色

## Keyword abilities.

keyword-deathtouch = 接死
keyword-defender = 防衛
keyword-double-strike = 二段攻撃
keyword-first-strike = 先制攻撃
keyword-flash = 瞬速
keyword-flying = 飛行
keyword-haste = 速攻
keyword-hexproof = 呪禁
keyword-indestructible = 破壊不能
keyword-lifelink = 絆魂
keyword-menace = 威迫
keyword-reach = 到達
keyword-trample = トランプル
keyword-trample-over-planeswalkers = プレインズウォーカー越えトランプル
keyword-vigilance = 警戒
keyword-phasing = フェイジング
keyword-changeling = 多相
keyword-shroud = 被覆
keyword-intimidate = 威嚇
keyword-fear = 畏怖
keyword-wither = 萎縮
keyword-infect = 感染
keyword-convoke = 召集
keyword-delve = 探査
keyword-improvise = 即席
keyword-assist = 助力
keyword-plainswalk = 平地渡り
keyword-islandwalk = 島渡り
keyword-swampwalk = 沼渡り
keyword-mountainwalk = 山渡り
keyword-forestwalk = 森渡り
keyword-split-second = 刹那
keyword-paradigm = 範型
keyword-epic = 歴伝
keyword-decayed = 腐敗
keyword-devoid = 欠色
keyword-fuse = 融合
keyword-cipher = 暗号
keyword-shadow = シャドウ
keyword-horsemanship = 馬術
keyword-banding = バンド
keyword-daybound = 日暮
keyword-nightbound = 夜明
keyword-start-your-engines = エンジン始動！
keyword-compleated = 完成化
keyword-rebound = 反復
keyword-jump-start = 再活
keyword-aftermath = 余波
keyword-enlist = 徴募
keyword-partner = 共闘
keyword-choose-a-background = 背景選択
keyword-doctors-companion = ドクターのコンパニオン
keyword-read-ahead = 先読み

## Filters: nouns.

noun-permanent = パーマネント
noun-spell = 呪文
noun-card = カード
noun-object = オブジェクト
noun-token = トークン
noun-subtype = { $subtype }
filter-typed-noun = { $types }・{ $noun }
filter-types = { $first }・{ $second }

## Filters: modifiers.

filter-nontoken = トークンでない{ $noun }
filter-untapped = アンタップ状態の{ $noun }
filter-tapped = タップ状態の{ $noun }
filter-unblocked = ブロックされていない{ $noun }
filter-blocked = ブロックされた{ $noun }
filter-attacking = 攻撃している{ $noun }
non-type = { $kind }でない
non-color = { $color }でない
filter-colorless = 無色の{ $noun }
non-supertype = { $supertype }でない
filter-negated = { $words }{ $noun }
filter-supertype = { $supertype }{ $noun }
filter-color = { $color }の{ $noun }
filter-subtype = { $subtype }・{ $noun }
non-subtype = { $subtype }でない
filter-with = { $keyword }を持つ{ $noun }
filter-without = { $keyword }を持たない{ $noun }
filter-attacking-alone = 単独で攻撃している{ $noun }
filter-blocking-alone = 単独でブロックしている{ $noun }
filter-banded-with = { $other }とバンドを組んでいる{ $noun }
filter-in-combat = 戦闘に参加している{ $noun }
filter-declared-this-combat = 攻撃か防御に指定された{ $noun }
filter-not-declared-this-combat = 攻撃にも防御にも指定されていない{ $noun }
filter-attached-to-permanent = パーマネントにつけられている{ $noun }
filter-exiled-with-it = このパーマネントによって追放された{ $noun }
filter-mana-value = マナ総量が{ $value }の{ $noun }
filter-mana-value-odd = マナ総量が奇数の{ $noun }
filter-mana-value-even = マナ総量が偶数の{ $noun }
filter-mana-value-range = マナ総量が{ $min }から{ $max }の{ $noun }
filter-mana-value-at-most = マナ総量が{ $value }以下の{ $noun }
filter-mana-value-at-least = マナ総量が{ $value }以上の{ $noun }
filter-power-at-least = パワーが{ $value }以上の{ $noun }
filter-you-control = あなたがコントロールしている{ $noun }
filter-you-dont-control = あなたがコントロールしていない{ $noun }
filter-except = { $what }でない{ $noun }
filter-except-unsaid = { $noun }（例外あり）
filter-with-counters = カウンターが置かれている{ $noun }
filter-with-no-counters = カウンターが置かれていない{ $noun }
filter-with-counter-kind = { $counter }カウンターが置かれている{ $noun }
filter-with-counters-at-least = { $counter }カウンターが{ $min }個以上置かれている{ $noun }
filter-with-no-counter-kind = { $counter }カウンターが置かれていない{ $noun }
filter-named = 《{ $name }》という名前の{ $noun }
filter-not-named = 《{ $name }》という名前でない{ $noun }
filter-opponent-controls = 対戦相手がコントロールしている{ $noun }
filter-in-your-graveyard = あなたの墓地にある{ $noun }
filter-in-your-library = あなたのライブラリーにある{ $noun }
filter-in-your-hand = あなたの手札にある{ $noun }
filter-in-a-graveyard = 墓地にある{ $noun }
filter-in-a-library = ライブラリーにある{ $noun }
filter-in-a-hand = 手札にある{ $noun }
filter-in-exile = 追放領域にある{ $noun }
filter-in-the-command-zone = 統率領域にある{ $noun }
filter-outside-the-game = ゲームの外部にある{ $noun }

## Filters: determiners.

filter-this = これ
filter-attached = つけられているパーマネント
filter-another = 他の{ $phrase }
filter-other = 他の{ $phrase }
article-a = { $phrase }

## Targets.

target-opponent = 対戦相手
target-player = プレイヤー
target-any = { $count ->
    [one] 1つ
   *[other] 対象
}
target-player-or-planeswalker = プレイヤーやプレインズウォーカー
target-triggered-ability = 誘発型能力
target-loyalty-ability = 忠誠度能力
target-activated-ability = 起動型能力
target-activated-or-triggered-ability = 起動型能力や誘発型能力
target-of-source = { $source }の{ $noun }
target-from-source = { $source }である発生源からの{ $noun }
target-single-target = 対象を1つだけ持つ{ $noun }
target-with-targets = 1つ以上の対象を持つ{ $noun }
target-that-targets = { $objects }を対象とする{ $noun }
target-that-targets-player = { $player ->
    [you] あなた
    [opponent] 対戦相手
   *[other] プレイヤー
}を対象とする{ $noun }
target-that-targets-player-or = { $player ->
    [you] あなた
    [opponent] 対戦相手
   *[other] プレイヤー
}か{ $objects }を対象とする{ $noun }
target-word = 対象の{ $what }
target-another = 他の{ $target }
target-other = 他の{ $target }
target-divided-at-most = 最大{ $amount }
target-divided-up-to = 最大{ $count }つの{ $target }に割り振られた{ $amount }
target-divided-any = 望む数の{ $target }に割り振られた{ $amount }
target-exactly = ちょうど{ $count }つの{ $target }
target-up-to = 最大{ $count }つの{ $target }
target-any-number = 望む数の{ $target }
target-up-to-one = 最大1つの{ $target }
target-stated-number = 指定された数
target-with-condition = { $spec }（{ $condition }）

## What several targets or chosen objects must have together.

together-total-mana-value-at-most = マナ総量の合計が{ $value }以下
together-limited-total-mana-value = マナ総量の合計に上限あり
together-total-mana-value-at-least = マナ総量の合計が{ $value }以上
together-total-mana-value-x = マナ総量の合計がX
together-a-total-mana-value = マナ総量の合計が指定の値
together-total-power-at-least = パワーの合計が{ $value }以上
together-total-power-at-most = パワーの合計が{ $value }以下
together-limited-total-power = パワーの合計に上限あり
together-share-card-type = カード・タイプを共有する
together-share-permanent-type = パーマネント・タイプを共有する
together-share-creature-type = クリーチャー・タイプを共有する
together-share-color = 色を共有する
together-share-land-type = 土地タイプを共有する
together-same-name = 同じ名前を持つ
together-share-no-card-type = カード・タイプを共有しない
together-share-no-permanent-type = パーマネント・タイプを共有しない
together-share-no-creature-type = クリーチャー・タイプを共有しない
together-share-no-color = 色を共有しない
together-share-no-land-type = 土地タイプを共有しない
together-share-no-name = それぞれ異なる名前を持つ
together-different-names = それぞれ異なる名前を持つ
together-mana-symbols = { $color }のマナ・シンボルを{ $count }個以上持つ
together-card-types = カード・タイプが合計{ $count }種類以上
together-one-per-description = { $count }つの条件それぞれにつき最大1つ
# $what: what the chosen object is, with its article ("a Plains").
together-that-is = { $what }であるもの
together-at-most = 最大{ $count }つ
together-at-most-stated = 最大で指定された数
together-at-least = { $count }つ以上
together-at-least-stated = 指定された数以上
together-different-powers = それぞれ異なるパワーを持つ
together-equal-toughness = 同じタフネスを持つ
together-different-mana-values = それぞれ異なるマナ総量を持つ
together-same-owner = 同じオーナーの
together-same-name-as-different = それぞれがそれらのうち異なる1つと同じ名前を持つ
together-one-per-card-type = それらのカード・タイプそれぞれにつき最大1つ、そのタイプのもの

## Costs.

cost-tap-symbol = {"{"}T{"}"}
cost-untap-symbol = {"{"}Q{"}"}
cost-sacrifice-this = これを生け贄に捧げる
cost-loyalty-plus = +{ $count }
cost-loyalty-minus = −{ $count }
cost-loyalty-zero = 0
cost-loyalty-minus-x = −X
cost-sacrifice = { $what }1つを生け贄に捧げる
cost-discard-a-card = カード1枚を捨てる
cost-discard = { $what }1枚を捨てる
cost-mill = { $count ->
    [one] カード1枚を切削する
   *[other] カード{ $count }枚を切削する
}
cost-exile-top = { $count ->
    [one] あなたのライブラリーの一番上のカード1枚を追放する
   *[other] あなたのライブラリーの一番上からカード{ $count }枚を追放する
}
cost-discard-this = このカードを捨てる
cost-discard-hand = あなたの手札を捨てる
cost-reveal-hand = あなたの手札を公開する
cost-discard-x = カードX枚を捨てる
cost-discard-x-matching = { $what }X枚を捨てる
cost-discard-x-at-random = カードX枚を無作為に選んで捨てる
cost-discard-count = { $what }{ $count }枚を捨てる
cost-discard-count-same-name = 同じ名前を持つ{ $what }{ $count }枚を捨てる
cost-sacrifice-x = { $what }X個を生け贄に捧げる
cost-discard-a-card-at-random = カード1枚を無作為に選んで捨てる
cost-reveal-from-hand = あなたの手札から{ $what }1枚を公開する
cost-reveal-count = あなたの手札から{ $what }{ $count }枚を公開する
cost-reveal-count-sharing-a-color = あなたの手札から共通の色を持つ{ $what }{ $count }枚を公開する
cost-reveal-this = このカードを公開する
cost-reveal-chosen-creature-type = 選ばれたクリーチャー・タイプを公開する
cost-reveal-chosen-player = 選んだプレイヤーを公開する
cost-remove-counters = これから{ $counters }を取り除く
cost-put-counters = これの上に{ $counters }を置く
cost-exile-this = これを追放する
cost-exile-this-from-hand = このカードをあなたの手札から追放する
cost-return-this = これをオーナーの手札に戻す
cost-put-this-on-bottom = これをオーナーのライブラリーの一番下に置く
cost-roll-die = { $sides }面ダイスを1個振る
cost-opponent-gains-life = 対戦相手1人が{ $count }点のライフを得る
cost-unattach = { $what }をはずす
cost-tap-an-untapped = アンタップ状態の{ $what }1つをタップする
cost-tap-untapped = アンタップ状態の{ $what }{ $count }つをタップする
cost-tap-untapped-sharing-a-creature-type = クリーチャー・タイプを共有するアンタップ状態の{ $what }{ $count }つをタップする
cost-tap-any-number = アンタップ状態の{ $what }を望む数タップする
cost-tap-total-power = パワーの合計が{ $power }以上になるように、アンタップ状態の{ $what }を望む数タップする
cost-tap-or-pay = アンタップ状態の{ $what }1つをタップするか、{ $mana }を支払う
cost-return = { $what }1つをオーナーの手札に戻す
cost-return-x = { $what }X個をオーナーの手札に戻す
cost-return-count = { $what }{ $count }つをオーナーの手札に戻す
cost-put-into-graveyard = { $what }1つをオーナーの墓地に置く
cost-put-into-graveyard-count = { $what }{ $count }つをオーナーの墓地に置く
cost-put-on-top = { $what }1つをオーナーのライブラリーの一番上に置く
cost-put-on-top-count = { $what }{ $count }つをオーナーのライブラリーの一番上に置く
cost-put-on-bottom = { $what }1つをオーナーのライブラリーの一番下に置く
cost-put-on-bottom-count = { $what }{ $count }つをオーナーのライブラリーの一番下に置く
cost-exile = { $what }1つを追放する
cost-exile-count = { $what }{ $count }つを追放する
cost-crew = 搭乗{ $count }
cost-saddle = 騎乗{ $count }
cost-waterbend = 水操り{ $mana }
cost-pay-life = { $count }点のライフを支払う
cost-pay-mana = { $mana }を支払う
cost-pay-x-life = X点のライフを支払う
# $energy: energy symbols ("{E}{E}").
cost-pay-energy = { $energy }を支払う
cost-pay-x-energy = {"{"}E{"}"}をX個支払う
cost-pay-energy-its-mana-value = そのマナ総量に等しい数の{"{"}E{"}"}を支払う
cost-pay-energy-amount = {"{"}E{"}"}を支払う
cost-blight = 荒廃{ $count }
cost-exert-this = これを消耗させる
cost-forage = 食料集め
cost-forage-or-pay = 食料集めをするか、{ $mana }を支払う
cost-collect-evidence = 証拠収集{ $amount }
cost-untap-a-tapped = タップ状態の{ $what }1つをアンタップする
cost-untap-tapped = タップ状態の{ $what }{ $count }つをアンタップする
cost-remove-counters-from = カウンターを取り除く
cost-remove-x-counters = カウンターをX個取り除く
cost-tap-x = アンタップ状態のパーマネントX個をタップする
cost-sacrifice-or-pay = 生け贄に捧げるか支払う
cost-exile-or-pay = 追放するか支払う
cost-may-tap-creatures-for-mana = クリーチャーをタップしてマナを支払う
cost-pay-life-amount = ライフを支払う
cost-sacrifice-all = すべて生け贄に捧げる
cost-behold-or-pay = 誇示するか支払う
cost-behold = 誇示する
cost-exile-any-number = 望む数を追放する
cost-sacrifice-any-number = 望む数を生け贄に捧げる
cost-choose-object = オブジェクトを1つ選ぶ
cost-choose-creature-type = クリーチャー・タイプを1つ選ぶ
cost-blight-x = 荒廃X
cost-choose-number = { $min }から{ $max }までの数1つを選ぶ
cost-discard-or-pay = 捨てるか支払う
cost-life-or-pay = ライフかマナを支払う
cost-discard-or-life = 捨てるかライフを支払う
cost-sacrifice-or-discard = 生け贄に捧げるか捨てる
cost-blight-or-pay = 荒廃するか支払う

## Costs paid as an effect resolves.

resolution-pay-mana = { $mana }を支払う
resolution-pay-life = { $life }点のライフを支払う
resolution-pay-mana-and-life = { $mana }と{ $life }点のライフを支払う
resolution-pay-some-life = ライフを支払う
resolution-waterbend = 水操り{ $mana }
resolution-discard = カード{ $count }枚を捨てる
resolution-discard-at-random = カード{ $count }枚を無作為に選んで捨てる
resolution-poison = 毒カウンター{ $count }個を得る
resolution-sacrifice = { $what }1つを生け贄に捧げる
resolution-sacrifice-several = { $what }{ $count }つを生け贄に捧げる
resolution-sacrifice-or-discard = { $sacrifice }1つを生け贄に捧げるか、{ $discard }1枚を捨てる
resolution-behold = { $what }を誇示する
resolution-pay-mana-any = マナを支払う
resolution-times = それぞれにつき{ $cost }
resolution-pay-any-amount-of = 好きな量の{ $mana }を支払う（{ $mana }のマナのみ）
resolution-pay-any-number-of-times = { $mana }を好きな回数支払う
# $energy: energy symbols ("{E}{E}").
resolution-pay-energy = { $energy }を支払う
resolution-pay-some-energy = エネルギーを支払う
resolution-pay-any-amount-of-energy = 好きな量のエネルギーを支払う
resolution-pay-any-amount-of-life = 好きな点数のライフを支払う
resolution-pay-mana-cost = そのマナ・コストを支払う
resolution-pay-mana-cost-reduced = { $mana }少ないそのマナ・コストを支払う
resolution-discard-matching = { $what }1枚を捨てる
resolution-exile-from-graveyard = あなたの墓地からカード{ $count }枚を追放する
resolution-pay-and-exile-from-graveyard = { $mana }を支払い、あなたの墓地からカード{ $count }枚を追放する
resolution-pay-and-sacrifice = { $mana }を支払い、{ $what }1つを生け贄に捧げる
resolution-forage = 食料集め（あなたの墓地からカード3枚を追放するか、食物1つを生け贄に捧げる）
resolution-collect-evidence = 証拠収集{ $amount }
resolution-exile-and-collect-evidence = それを追放し、証拠収集{ $amount }を行う
resolution-either = { $first }か、{ $second }
resolution-both = { $first }と、{ $second }

## Counters.

counter-devotion = 献身
counter-plus-one = +1/+1
counter-minus-one = -1/-1
counter-loyalty = 忠誠

counter-minus0-minus1 = -0/-1
counter-minus0-minus2 = -0/-2
counter-plus0-plus1 = +0/+1
counter-plus1-plus0 = +1/+0
counter-plus2-plus2 = +2/+2
counter-minus2-minus1 = -2/-1
counter-plus2-plus0 = +2/+0
counter-plus1-plus2 = +1/+2
counter-plus0-plus2 = +0/+2
counter-minus2-minus2 = -2/-2
counter-minus1-minus0 = -1/-0
counter-death = 死
counter-shell = 殻
counter-echo = 木霊
counter-fungus = 菌類
counter-rust = 腐食
counter-vortex = 渦
counter-awakening = 覚醒
counter-bait = 餌
counter-fury = 激情
counter-fuse = 導火線
counter-blaze = 猛火
counter-bribery = 賄賂
counter-brick = 煉瓦
counter-blight = 荒廃
counter-blood = 血
counter-bloodstain = 血痕
counter-book = 本
counter-bore = 穿孔
counter-carrion = 腐肉
counter-charge = 蓄積
counter-credit = クレジット
counter-cube = 立方体
counter-fade = 消散
counter-filibuster = 牛歩
counter-gem = 宝石
counter-glyph = 秘文
counter-matrix = マトリックス
counter-muster = 召集
counter-pin = ピン
counter-pupa = 蛹
counter-ritual = 儀式
counter-scream = 絶叫
counter-sleep = 睡眠
counter-tide = 潮汐
counter-theft = 窃盗
counter-takeover = 乗っ取り
counter-valor = 武勇
counter-foreshadow = 予示
counter-bounty = 賞金
counter-cage = 檻
counter-enlightened = 啓発
counter-chorus = 合唱
counter-coin = 硬貨
counter-conqueror = 征服者
counter-corpse = 死体
counter-deathtouch = 接死
counter-decayed = 腐敗
counter-hope = 希望
counter-burden = 重荷
counter-influence = 影響
counter-ribbon = リボン
counter-shadow = 影
counter-depletion = 枯渇
counter-defense = 守備
counter-divinity = 神性
counter-doom = 破滅
counter-double-strike = 二段攻撃
counter-dread = 戦慄
counter-dream = 夢
counter-duty = 義務
counter-ember = 残り火
counter-eon = 永劫
counter-everything = 万能
counter-fate = 運命
counter-feather = 羽根
counter-fellowship = 旅の仲間
counter-fetch = 回収
counter-film = フィルム
counter-finality = 終了
counter-fire = 炎
counter-first-strike = 先制攻撃
counter-flame = 火炎
counter-flood = 洪水
counter-flying = 飛行
counter-ghostform = ゴーストフォーム
counter-gold = 金
counter-growth = 成長
counter-haste = 速攻
counter-hatching = 孵化
counter-healing = 治癒
counter-hexproof = 呪禁
counter-hexproof-from-white = 呪禁（白）
counter-hexproof-from-blue = 呪禁（青）
counter-hexproof-from-black = 呪禁（黒）
counter-hexproof-from-red = 呪禁（赤）
counter-hexproof-from-green = 呪禁（緑）
counter-hexproof-from-monocolored = 呪禁（単色）
counter-hexproof-from-multicolored = 呪禁（多色）
counter-hexproof-from-artifacts = 呪禁（アーティファクト）
counter-hexproof-from-battles = 呪禁（バトル）
counter-hexproof-from-creatures = 呪禁（クリーチャー）
counter-hexproof-from-enchantments = 呪禁（エンチャント）
counter-hexproof-from-instants = 呪禁（インスタント）
counter-hexproof-from-lands = 呪禁（土地）
counter-hexproof-from-planeswalkers = 呪禁（プレインズウォーカー）
counter-hexproof-from-sorceries = 呪禁（ソーサリー）
counter-hone = 研磨
counter-hoofprint = 蹄跡
counter-hour = 時刻
counter-hourglass = 砂時計
counter-ice = 氷
counter-hunger = 飢餓
counter-impostor = 偽者
counter-incarnation = 化身
counter-incubation = 培養
counter-indestructible = 破壊不能
counter-ingenuity = 創意
counter-intervention = 介入
counter-invasion = 侵攻
counter-invitation = 招待
counter-javelin = 投げ槍
counter-judgment = 裁き
counter-ki = 気
counter-knowledge = 知識
counter-landmark = 名所
counter-level = レベル
counter-lifelink = 絆魂
counter-loot = 戦利品
counter-lore = 伝承
counter-luck = 幸運
counter-manifestation = 顕現
counter-mannequin = マネキン
counter-menace = 威迫
counter-mining = 採掘
counter-nest = 巣
counter-net = 網
counter-night = 夜
counter-oil = 油
counter-isolation = 隔離
counter-crystal = 水晶
counter-bloodline = 血統
counter-croak = 鳴き声
counter-harmony = 調和
counter-suspect = 容疑
counter-omen = 前兆
counter-page = ページ
counter-rope = ロープ
counter-experience = 経験
counter-palliation = 緩和
counter-peace = 平和
counter-petrification = 石化
counter-phylactery = 聖句箱
counter-phyresis = ファイレクシア化
counter-plague = 疫病
counter-plan = 計画
counter-plot = 策略
counter-point = 得点
counter-poison = 毒
counter-rad = 放射線
counter-energy = エネルギー
counter-blessing = 祝福
counter-contract = 契約
counter-odor = 悪臭
counter-discovery = 発見
counter-kick = キック
counter-contested = 係争
counter-story = 物語
counter-possession = 憑依
counter-pressure = 圧力
counter-prey = 獲物
counter-promotion = 昇進
counter-hit = 標的
counter-age = 経年
counter-aim = 照準
counter-arrowhead = 矢尻
counter-silver = 銀
counter-egg = 卵
counter-mire = 泥沼
counter-collection = 収集
counter-quest = 探索
counter-rally = 結集
counter-reach = 到達
counter-refine = 改善
counter-rejection = 拒絶
counter-rev = 回転数
counter-revival = 復活
counter-shield = 盾
counter-sin = 罪
counter-skewer = 串刺し
counter-slime = ぬめり
counter-soul = 魂
counter-saurian = 恐竜
counter-stash = 隠し財産
counter-study = 学習
counter-storage = 貯蔵
counter-strife = 闘争
counter-eyeball = 眼球
counter-exalted = 賛美
counter-spite = 悪意
counter-spore = 胞子
counter-stun = 麻痺
counter-supply = 補給
counter-task = 任務
counter-time = 時間
counter-tower = 塔
counter-trample = トランプル
counter-training = 訓練
counter-trap = 罠
counter-unity = 結束
counter-velocity = 速度
counter-unlock = 解錠
counter-verse = 詩句
counter-aegis = 神盾
counter-arrow = 矢
counter-infection = 感染
counter-petal = 花弁
counter-soot = 煤
counter-vigilance = 警戒
counter-vitality = 活力
counter-void = 虚無
counter-acorn = ドングリ
counter-corruption = 堕落
counter-hatchling = 孵化
counter-voyage = 航海
counter-despair = 絶望
counter-descent = 降下
counter-winch = ウインチ
counter-wind = 風
counter-wish = 願い
counter-treasure = 宝物
counter-elixir = 霊薬
counter-pain = 苦痛
counter-magnet = 磁石
counter-memory = 記憶
counter-intel = 諜報
counter-reprieve = 猶予
counter-feeding = 給餌
counters = { $counter }カウンター{ $count }個

## Abilities, by their keyword or kind.

keyword-cost-its-mana-cost = そのマナ・コストに等しい
keyword-cost-its-mana-cost-less = そのマナ・コストより{"{"}{ $count }{"}"}少ない
keyword-cost-its-mana-value = {"{"}X{"}"}（Xはそのマナ総量）
ability-kicker = キッカー{ $cost }
ability-kicker-costs = キッカー―{ $costs }
ability-multikicker = 多重キッカー{ $cost }
ability-buyback = バイバック{ $costs }
ability-replicate = 複製{ $cost }
ability-repeatable-additional-cost = この呪文を唱えるための追加コストとして、あなたは{ $cost }を望む回数だけ支払ってもよい。
ability-replicate-costs = 複製―{ $costs }
ability-replicate-its-mana-cost = 複製（複製コストはその呪文のマナ・コストに等しい）
ability-squad = 分隊{ $costs }
ability-offspring = 後見{ $cost }
ability-flashback = フラッシュバック{ $cost }
ability-miracle = 奇跡{ $cost }
ability-madness = マッドネス{ $cost }
ability-warp = ワープ{ $cost }
ability-warp-with = ワープ―{ $cost }、{ $costs }
ability-blitz = 疾駆{ $cost }
ability-blitz-with = 疾駆―{ $cost }、{ $costs }
ability-freerunning = フリーランニング{ $cost }
ability-freerunning-with = フリーランニング―{ $costs }
ability-dash = 疾駆{ $cost }
ability-mayhem = 騒乱{ $cost }
ability-mayhem-plain = 騒乱
ability-harmonize = 協和{ $cost }
ability-beam-me-up = ビーム・ミー・アップ{ $cost }
ability-escape = 脱出―{ $cost }, { $costs }
ability-disturb = 降霊{ $cost }
ability-more-than-meets-the-eye = 隠されし真の姿{ $cost }
ability-emerge = 現出{ $cost }
ability-escalate = 増呈―{ $costs }
ability-splice = 連繋（{ $onto }）{ $costs }
ability-spliced = { $card }が連繋されている
ability-entwine = 双呪{ $costs }
ability-offering = { $quality }献身
ability-cleave = 切除{ $cost }
ability-overload = 超過{ $cost }
ability-foretell = 予顕{ $cost }
ability-suspend = 待機{ $count }—{ $cost }
ability-suspend-gained = 待機
ability-companion = 相棒
ability-equip = 装備{ $cost }
ability-equip-plain = 装備
ability-equip-planeswalker = 装備（プレインズウォーカー）{ $cost }
ability-equip-quality = 装備（{ $what }）{ $cost }
ability-typecycling = { $kind }サイクリング{ $cost }
ability-cycling = サイクリング{ $cost }
ability-cycling-with = サイクリング―{ $other }
ability-station = 駐留
ability-reconfigure = 換装{ $cost }
ability-reconfigure-with = 換装―{ $costs }
ability-embalm = 不朽{ $cost }
ability-encore = 再演{ $cost }
ability-eternalize = 永遠{ $cost }
ability-eternalize-with = 永遠―{ $cost }, { $other }
ability-unearth = 蘇生{ $cost }
ability-unearth-with = 蘇生―{ $costs }
ability-scavenge = 活用{ $cost }
ability-ninjutsu = 忍術{ $cost }
ability-commander-ninjutsu = 統率者忍術{ $cost }
ability-impending = 予兆{ $count }―{ $cost }
ability-bestow = 授与{ $cost }
ability-bestow-with = 授与―{ $costs }
ability-mutate = 変容{ $cost }
ability-teamwork = チームワーク{ $count }
ability-toxic = 毒性{ $count }
# $land: the kind of land walked, as a filter (rule 702.14a: "nonbasic land").
ability-landwalk = { $land }渡り
ability-bands-with-other = 他の{ $what }とのバンド
ability-enchant = エンチャント（{ $what }）
ability-enchant-player = エンチャント（プレイヤー）
ability-costs-effect = { $costs }：{ $effect }
ability-mana-costs-effect = { $costs }：{ $effect }。
ability-triggered = 誘発型能力：{ $effect }
ability-static = 常在型能力
ability-spell-modes = 以下から1つを選ぶ ― { $modes }
ability-mode-sep = { $first } ／ { $rest }
ability-additional-cost = 追加コスト
ability-flashback-additional-cost = フラッシュバック
ability-affinity = 親和
ability-costs-less = コスト軽減
ability-hexproof-from = 呪禁
ability-hexproof-from-abilities = 起動型能力と誘発型能力からの呪禁
ability-costs-less-by = コスト軽減
ability-costs-more-by = コスト増加
ability-costs-less-mana = コスト軽減
ability-costs-more-mana = コスト増加
ability-alternative-cost = 代替コスト
ability-flash-if-paying = 瞬速
ability-spend-only-color-on-x = Xには有色マナのみを支払う
ability-spend-only-mana-from = この呪文を唱えるためには{ $sources }によって生み出されたマナしか支払えない
ability-cant-spend-mana = この呪文を唱えるためにマナを支払うことはできない
ability-protection-from = プロテクション
ability-protection-keeping-auras = プロテクション
ability-cast-from-graveyard-with-costs = あなたの墓地から唱える
ability-cast-from-graveyard-if = あなたの墓地から唱える
ability-cast-from-exile = 追放領域から唱える
ability-cast-from-command-zone = 統率領域から唱える
ability-flash-if = 瞬速
ability-cast-only = 唱える条件
ability-plot = 計画
ability-cast-from-graveyard-using = あなたの墓地から唱える
ability-equip-costs-less = 装備コスト軽減
ability-casualty = 犠牲
ability-casualty-x = 犠牲X
ability-conspire = 共謀
ability-sneak = 潜入
ability-optional-additional-cost = 任意の追加コスト
ability-web-slinging = ウェブ・スリング
ability-gift = 贈呈
ability-evoke = 想起
ability-morph = 変異
ability-disguise = 変装
ability-disguise-costs-less = 変装コスト軽減

## Mana.

mana-any-color = 好きな色のマナ
mana-one-of-any-color = 好きな色のマナ1点
mana-any-one-color = 好きな色1色のマナ{ $count }点
mana-or = { $first }か{ $second }
mana-times = { $mana } × { $count }
mana-any-combination = 好きな色の組み合わせのマナ
mana-some = マナ
mana-pool-empty = （空）

## Effects in a few words.

effect-nothing = 何もしない
effect-then = { $first }、その後{ $then }
effect-if-able = 可能なら、{ $effect }
effect-you-may = （任意）{ $effect }
effect-repeat-process = この手順を繰り返す：{ $effect }
effect-keep-won-flip = 勝ったコイン投げを残す
effect-keep-lost-flip = 負けたコイン投げを残す
effect-keep-heads = 表が出たコインを残す
effect-keep-tails = 裏が出たコインを残す
effect-guess-yes = そうであると推測する
effect-guess-no = そうではないと推測する
effect-guess-kind = { $kind }であると推測する
effect-guess-not-kind = { $kind }ではないと推測する
effect-copy-a-card = カードのコピーを作る
effect-choose = 選ぶ：{ $options }
effect-choose-direction = 左か右を選ぶ
effect-direction-left = 左
effect-direction-right = 右
effect-or = { $first }か{ $second }
effect-deal-damage = { $to }に{ $amount }点のダメージを与える
effect-the-target = 対象
effect-each = 各{ $what }
effect-it = それ
effect-gain-life-you = { $amount }点のライフを得る
effect-gain-life = { $player }は{ $amount }点のライフを得る
effect-lose-life-you = { $amount }点のライフを失う
effect-lose-life = { $player }は{ $amount }点のライフを失う
effect-draw-you = { $cards }を引く
effect-draw = { $player }は{ $cards }を引く
effect-discard-you = { $cards }を捨てる
effect-discard = { $player }は{ $cards }を捨てる
effect-discard-hand-you = あなたの手札を捨てる
effect-discard-hand = { $player }は手札を捨てる
effect-mill-you = { $cards }を切削する
effect-mill = { $player }は{ $cards }を切削する
effect-cards = カード{ $count }枚
effect-fateseal = 運命封印{ $amount }を行う
effect-scry = 占術{ $amount }を行う
effect-roll-die = { $sides }面ダイスを1個振る
effect-roll-dice = { $sides }面ダイスを{ $count }個振る
effect-keep-result = { $that }を選ぶ（もう一方の結果は{ $other }）
effect-roll-again = もう一度振る
effect-reroll-stored-results = 保存された結果を望む数振り直す
effect-venture = ダンジョンを探索する
effect-venture-into-undercity = 地下街を探索する
effect-become-monarch-you = 統治者になる
effect-become-monarch = { $player }は統治者になる
effect-take-initiative-you = イニシアチブを得る
effect-take-initiative = { $player }はイニシアチブを得る
effect-surveil = 諜報{ $amount }を行う
effect-adapt = 順応{ $amount }を行う
effect-next-adapt-ignores-counters = このターン、次に{ $what }が順応を行うとき、それは+1/+1カウンターが置かれていないかのように順応を行う
effect-destroy = { $what }を破壊する
effect-exile = { $what }を追放する
effect-sacrifice-you = { $what }を生け贄に捧げる
effect-sacrifice = { $player }は{ $what }を生け贄に捧げる
effect-controller-sacrifices = そのコントローラーは{ $what }を生け贄に捧げる
effect-tap = { $what }をタップする
effect-untap = { $what }をアンタップする
effect-tap-and-untap = 同時に{ $tapped }をタップし、{ $untapped }をアンタップする
effect-put-into-command-zone = { $what }を統率領域に置く
effect-return-to-hand = { $what }をオーナーの手札に戻す
effect-learn = 履修を行う
effect-put-onto-battlefield-what = { $what }を戦場に出す
effect-turn-face-up = { $what }を表向きにする
effect-turn-face-down = { $what }を裏向きにする
effect-transform = { $what }を変身させる
effect-convert = { $what }を転換させる
effect-flip = { $what }を反転する
effect-return-flipped = { $what }を反転した状態で戦場に戻す
effect-meld = これと{ $what }を追放し、その後それらを合体させる
effect-meld-tapped = これと{ $what }を追放し、その後それらをタップ状態で合体させる
effect-counter = 対象を打ち消す
effect-vote-again = 追加で1回投票する
effect-counter-to-library-top = 対象を打ち消し、オーナーのライブラリーの一番上に置く
effect-counter-to-library-bottom = 対象を打ち消し、オーナーのライブラリーの一番下に置く
effect-pump = ターン終了時まで、{ $what }は{ $power }/{ $toughness }の修整を受ける
effect-gets = { $what }は{ $power }/{ $toughness }の修整を受ける
effect-gains = { $what }は{ $ability }を得る
effect-cant-block = { $what }はブロックできない
effect-cant-be-blocked = { $what }はブロックされない
effect-cant-be-blocked-by = { $what }は{ $blockers }によってはブロックされない
effect-changes = { $what }は変化する
effect-until-end-of-turn = ターン終了時まで、{ $effect }
effect-becomes = { $what }は{ $loses ->
    [yes] すべての能力を失い、{ $kind }になる
   *[no] { $kind }になる
}
effect-with-base-pt = 基本のパワーとタフネスが{ $power }/{ $toughness }の{ $kind }
effect-loses-all-abilities = { $what }はすべての能力を失う
effect-put-counters = { $what }の上に{ $counters }を置く
effect-remove-counters = { $what }から{ $counters }を取り除く
effect-tokens = { $token }・トークン{ $count }体
effect-create = { $tokens }を生成する
effect-create-attached = { $what }につけられた状態で{ $tokens }を生成する
effect-add = { $mana }を加える
effect-player-adds = { $player }は{ $mana }を加える
effect-search = あなたのライブラリーから{ $what }を探す
effect-search-then = あなたのライブラリーから{ $what }を探し、{ $then }
effect-search-shuffle = あなたのライブラリーから{ $what }を探し、その後切り直す
effect-search-then-shuffle = あなたのライブラリーから{ $what }を探し、{ $then }、その後切り直す
effect-search-up-to = 最大{ $count }枚の{ $what }
effect-put-into-hand = { $count ->
    [one] それをあなたの手札に加える
   *[other] それらをあなたの手札に加える
}
effect-put-onto-battlefield = { $count ->
    [one] それを戦場に出す
   *[other] それらを戦場に出す
}
effect-put-onto-battlefield-tapped = { $count ->
    [one] それをタップ状態で戦場に出す
   *[other] それらをタップ状態で戦場に出す
}
effect-put-into-graveyard = { $count ->
    [one] それをあなたの墓地に置く
   *[other] それらをあなたの墓地に置く
}
effect-exile-it = { $count ->
    [one] それを追放する
   *[other] それらを追放する
}
effect-put-on-top = { $count ->
    [one] それを一番上に置く
   *[other] それらを一番上に置く
}
effect-other = カードに書かれていることを行う
effect-this = これ
effect-target = 対象

## Players, as an effect names them.

player-ref-you = あなた
player-ref-target = 対象のプレイヤー
player-ref-each-opponent = 各対戦相手
player-ref-each-player = 各プレイヤー
player-ref-defending = 防御プレイヤー
player-ref-that-player = そのプレイヤー

## "Your choice of" options.

option-search = { $zones }を探す
option-nothing = 何もしない
option-copy-card = { $card }をコピーする
option-unlock-door = { $door }を開放する
option-lock-door = { $door }を施錠する

## Zones.

zones-your-library = あなたのライブラリー
zones-your-graveyard = あなたの墓地
zones-your-hand = あなたの手札
zones-your-hand-and-graveyard = あなたの手札と墓地
zones-their-library = そのプレイヤーのライブラリー
zones-their-graveyard = そのプレイヤーの墓地
zones-their-permanents = そのプレイヤーがコントロールしているパーマネント
zones-moved = この方法で移動したカード
zones-top-of-library = ライブラリーの一番上から{ $count }枚のカード
zones-top-of-your-library = あなたのライブラリーの一番上のカード
zones-outside-the-game = ゲームの外部
zones-and = { $first }と{ $last }
zone-library = { $player }のライブラリー
zone-hand = { $player }の手札
zone-graveyard = { $player }の墓地
zone-battlefield = 戦場
zone-stack = スタック
zone-exile = 追放領域
zone-command = 統率領域
zone-phased-out = フェイズ・アウト中
zone-outside = ゲームの外部

## Choices answered by option number.

options-none = 選択肢なし
options-one = 選択肢{ $option }
options-several = 選択肢{ $options }

target-none = 対象なし

## A pending decision, named in a message.

decision-named = { $player }が{ $what }
decision-named-mulligan = 手札を残すかマリガンするかを選ぶ
decision-named-put-on-bottom = 手札から{ $cards }をライブラリーの一番下に置く
decision-named-declare-attackers = 攻撃クリーチャーを指定する
decision-named-choose-attackers = 攻撃するクリーチャーを選ぶ
decision-named-divide-blockers = クリーチャーを束に分ける
decision-named-declare-blockers = ブロック・クリーチャーを指定する
decision-named-assign-combat-damage = 戦闘ダメージを割り振る
decision-named-discard = { $cards }を捨てる
decision-named-legend-rule = どの{ $name }を残すかを選ぶ
decision-named-choose-whether = 次を行うかを選ぶ：{ $what }
decision-named-choose = 選択肢を選ぶ
decision-named-trigger-targets = { $source }の能力の対象を選ぶ
decision-named-spell-targets = { $spell }の対象を選ぶ
decision-named-trigger-mode = { $source }の能力のモードを選ぶ
decision-named-enter-number = 戦場に出るパーマネントのために{ $min }から{ $max }までの数を選ぶ
decision-named-enter-number-at-least = 戦場に出るパーマネントのために{ $min }以上の数を選ぶ
decision-named-enter-choice = 戦場に出るパーマネントのために選択を行う
decision-named-enter-as-copy = パーマネントが何のコピーとして戦場に出るかを選ぶ
decision-named-may-skip-step = { $step }を飛ばすかを選ぶ
decision-named-untap-step = どのパーマネントをアンタップするかを選ぶ
decision-named-may-skip-turn = そのターンを飛ばすかを選ぶ
decision-named-enter-choose-object = 戦場に出るパーマネントのためにオブジェクトを選ぶ
decision-named-enter-exiling = パーマネントが戦場に出るに際し、追放するカードを選ぶ
decision-named-enter-sacrificing = パーマネントが戦場に出るに際し、生け贄に捧げるパーマネントを選ぶ
decision-named-enter-revealing = パーマネントが戦場に出るに際し、公開するカードを選ぶ
decision-named-enter-only-if = パーマネントを戦場に出すために生け贄に捧げるか捨てるか追放するものを選ぶ
decision-named-choose-player = プレイヤーを1人選ぶ
decision-named-choose-enchanted = オーラが何にエンチャントするかを選ぶ
decision-named-miracle = 奇跡のためにカードを公開するかを選ぶ
decision-named-reveal-drawn = 引いたカードを公開するかを選ぶ
decision-named-choose-spell-mode = 呪文のモードを選ぶ
decision-named-assist = 呪文の支払いを手伝う
decision-named-pay-assisted = 呪文のコストの残りを支払う
decision-named-choose-mana-for-chosen-player = 他のプレイヤーの能力があなたに加えるマナを選ぶ
decision-named-dice-rolled = 振ったダイスをどうするかを選ぶ
decision-named-choose-sector = クリーチャーの区画を選ぶ
decision-named-choose-target-of-opponents-choice = 対戦相手の呪文や能力の対象を選ぶ
decision-named-opening-hand = ゲームを開始する手札を選ぶ
decision-named-prevention-shield = 軽減の盾が軽減するダメージを選ぶ
decision-named-shield-recipients = 盾が適用されるダメージを、それが与えられるプレイヤーやパーマネントの中から選ぶ
decision-named-optional-replacement = { $card }に置換効果を適用するかどうかを選ぶ
decision-named-order-library-cards = ライブラリーに置かれるカードの順番を決める
decision-named-order-graveyard-cards = 墓地に置かれるカードの順番を決める
decision-named-prevention-division = 軽減効果が軽減する量をダメージの間でどう割り振るかを選ぶ
decision-named-optional-redirection = ダメージを別の対象に与えるかどうかを選ぶ
decision-named-optional-prevention = ダメージを軽減するかどうかを選ぶ
cost-exile-paying-its-mana-cost = { $what }1つを追放し、そのマナ・コストを支払う
cost-mana-cost-of = { $what }のマナ・コストを支払う
counter-mine = 地雷
counter-shred = 寸断
counter-delay = 遅延
counter-currency = 通貨
counter-music = 音楽
counter-ore = 鉱石
counter-paralyzation = 麻痺
counter-polyp = ポリプ
counter-sleight = 早業
counter-slumber = 眠り
counter-wage = 賃金
counter-ingredient = 材料
counter-component = 構成要素
counter-necrodermis = ネクロダーミス
counter-brain = 脳
counter-cell = 細胞
counter-vow = 誓約
