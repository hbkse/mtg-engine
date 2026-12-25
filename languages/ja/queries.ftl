# The other queries' labels: casting, costs, targets, abilities,
# special actions, mana, playable cards, attacks and the board view.
#
# $cost, $mana and $symbol values are mana symbols ("{1}{R}") or a cost
# already in words; $name, $card, $source and $door are card names.

## An object as a label names it.

object-face-down-spell = 裏向きの呪文
object-face-down-creature = 裏向きのクリーチャー
object-face-down-land = 裏向きの土地
object-face-down-card = 裏向きのカード

## Choosing modes (rule 700.2).

# A number of modes to choose from $min to $max ("1 to 3").
modes-span = { $min }～{ $max }
modes-choose-one = 1つを選ぶ
# $count is a number or a span of numbers (modes-span).
modes-choose = { $count }つを選ぶ
# Rule 700.2d: "choose one. If [condition], choose [N] instead": $more is
# a number or a span.
modes-choose-more = { $count }つを選ぶ（条件を満たしているなら{ $more }つ）
# Rule 700.2i: $pawprints is the {P} symbols of the budget.
modes-choose-pawprints = 合計{ $pawprints }までのモードを選ぶ
# Rule 700.2d: $prompt is one of the modes-choose messages.
modes-repeatable = { $prompt }（同じモードを2回以上選んでもよい）
# Rule 700.2: an activated ability's "choose one that hasn't been chosen".
modes-choose-one-not-chosen = まだ選ばれていないものを1つ選ぶ
modes-choose-one-not-chosen-this-turn = このターンにまだ選ばれていないものを1つ選ぶ
# Rule 700.2h: a mode's line ($mode, card text) and its additional cost.
modes-with-cost = { $mode }（+{ $cost }）

## Casting a spell (queries::cast_info, queries::pending_cast).

# A face, half or other part of a card to cast: its name and mana cost.
cast-name-and-cost = { $name } { $cost }
cast-choose-face = 面を選ぶ
cast-choose-door = 唱えるドアを選ぶ
cast-choose-half = 唱える半分を選ぶ
cast-fused = 両方の半分を融合して唱える { $cost }
cast-choose-permanent-type = 唱えるときのカード・タイプを選ぶ
cast-choose-permission = どの効果によってプレイするかを選ぶ
cast-as-permanent-type = { $kind }・呪文として
cast-inset-adventure = 出来事
cast-inset-omen = 前兆
# Rules 716.3 / 721.3: $kind is cast-inset-adventure or cast-inset-omen.
cast-as-inset = { $kind }として唱える：{ $name } { $cost }
cast-prototyped = 試作で唱える：{ $cost } { $power }/{ $toughness }
# Rule 702.194a.
cast-teamwork-modes = チームワーク{ $count }：パワーの合計が{ $count }以上になるようにクリーチャーをタップして、{ $modes }つを選ぶ
cast-choose-x = Xを選ぶ
cast-choose-x-life = Xを選ぶ（X点のライフを支払う）
cast-choose-x-casualty = Xを選ぶ（犠牲X：パワーがX以上のクリーチャー1体を生け贄に捧げる）
cast-kicker = キッカー{ $cost }
cast-multikicker = 多重キッカー{ $cost }（何回でも）
cast-alternative = マナ・コストではなく{ $cost }を支払う
# Rules 118.9 / 601.2h: $sources names the permanents ("Treasure permanents").
cast-alternative-mana-from = マナ・コストではなく{ $cost }を支払う（{ $sources }から引き出したマナのみ）
cast-mana-from = これを唱えるためには{ $sources }によって生み出されたマナしか支払えない
cast-cant-spend-mana = これを唱えるためにマナを支払うことはできない
cast-life-or-pay = { $mana }ではなく{ $life }点のライフを支払う
cast-offspring = 後見{ $cost }：戦場に出たとき、これのトークンである1/1のコピー1体を生成する
cast-buyback = バイバック{ $cost }：解決時にこれを手札に戻す
cast-squad = 分隊{ $cost }：戦場に出たとき、支払った回数に等しい数の、これのコピーであるトークンを生成する
cast-repeatable-cost = { $cost }を望む回数だけ支払う
cast-replicate = 複製{ $cost }：支払った回数だけコピーする
# $gift is the card's gift line ("Gift a Food").
cast-gift = { $gift }：対戦相手に贈呈を約束する
cast-assist = 助力：対戦相手に支払いの手伝いを求める
cast-optional-cost = 追加で{ $cost }
cast-flash-surcharge = { $cost }を追加で支払い、瞬速を持っているかのように唱える
cast-own-flash = 他の効果ではなく、それ自身の能力によって瞬速を持っているかのように唱える
cast-flashback = フラッシュバック{ $cost }で唱えている
cast-plotted = 計画したカードをマナ・コストを支払うことなく唱えている
cast-phyrexian-one = { $symbol }の代わりに2点のライフを支払う
cast-phyrexian-several = ファイレクシア・マナをそれぞれ2点のライフで支払う
cast-life-for-mana-several = マナ・シンボルをそれぞれ2点のライフで支払う
cast-foretell = 予顕{ $action }
cast-foretell-detail = 今{ $action }を支払って裏向きに追放し、後のターンに{ $cost }で唱える
cast-foretell-detail-unpayable = 今{ $action }を支払って裏向きに追放する（後で唱えるための予顕コストはない）
cast-plot = 計画{ $cost }
cast-plot-detail = 今追放し、後のターンにマナ・コストを支払わずに唱える
cast-suspend = 待機{ $count }—{ $cost }
cast-suspend-detail = 時間カウンターを{ $count }個置いて追放し、アップキープごとに1個取り除き、最後の1個が取り除かれたら無料で唱える
cast-suspend-x-detail = 時間カウンターをX個（Xは0にできない）置いて追放し、アップキープごとに1個取り除き、最後の1個が取り除かれたら無料で唱える
# Rules 118.8 / 601.2b: $source is the permanent offering it.
cast-life-for-reduction = { $life }点のライフを支払う（{ $source }）：{ $mana }少なくなる
cast-mana-for-counters = 好きな点数のマナを支払う（{ $source }）：その数の{ $counter }カウンター
cast-pending-miracle = 奇跡コスト{ $mana }で唱えている
cast-pending-madness = マッドネス・コスト{ $mana }で唱えている
cast-pending-free = マナ・コストを支払うことなく唱えている
# Rule 118.9: $costs is the offered cost's parts.
cast-pending-rather = マナ・コストを支払う代わりに唱えている：{ $costs }

## Keywords' alternative costs (rule 118.9), by name.

cast-keyword-warp = ワープ
cast-keyword-blitz = 疾駆
cast-keyword-dash = 疾駆
cast-keyword-mayhem = 騒乱
cast-keyword-free = 無料
cast-keyword-airbend = 風操り
cast-keyword-foretell = 予顕
cast-keyword-waterbend = 水操り
cast-keyword-life = ライフ
cast-keyword-harmonize = 協和
cast-keyword-freerunning = フリーランニング
cast-keyword-escape = 脱出
cast-keyword-flashback = フラッシュバック
cast-keyword-evoke = 想起
cast-keyword-emerge = 現出
cast-keyword-bestow = 授与
cast-keyword-mutate = 変容
cast-keyword-overload = 超過
cast-keyword-cleave = 切除
cast-keyword-disturb = 降霊
cast-keyword-more-than-meets-the-eye = 隠されし真の姿
cast-escalate = 増呈―{ $costs }：最初のモード以外の各モードについて支払う
cast-entwine = 双呪―{ $costs }：すべてのモードを選ぶ
cast-splice = { $card }を連繋する（{ $costs }）
cast-offering = 献身：これらのうち1つを生け贄に捧げ、マナ・コストの差を支払ってもよい。インスタントを唱えられるときならいつでも唱えられる
cast-emerge = クリーチャー1体を生け贄に捧げる。そのマナ総量だけコストが減る
cast-keyword-impending = 予兆
cast-keyword-morph = 変異
cast-keyword-disguise = 変装
cast-keyword-sneak = 潜入
cast-keyword-web-slinging = ウェブ・スリング
cast-keyword-beam-me-up = ビーム・ミー・アップ
# An alternative cost a permanent allows, when the permanent is gone.
cast-keyword-alternative-cost = 代替コスト
# What a keyword's alternative cost does or is, after the cost.
cast-note-evoke = 戦場に出たとき生け贄に捧げる
cast-note-impending = 時間カウンターが置かれた状態で戦場に出て、最後の1個が取り除かれるまでクリーチャーではない
cast-note-morph = 裏向きの2/2クリーチャーとして唱える
cast-note-disguise = 護法{"{"}2{"}"}を持つ裏向きの2/2クリーチャーとして唱える
cast-note-mana-value = そのマナ総量
# What morph and disguise cast it face down as.
cast-face-down-morph = 2/2クリーチャー
cast-face-down-disguise = 護法{"{"}2{"}"}を持つ2/2クリーチャー
cast-without-paying = マナ・コストを支払うことなく
cast-life-equal-to-mana-value = そのマナ総量に等しい点数のライフ
# The permanent sneak, web-slinging and beam me up return.
cast-returned-sneak = あなたがコントロールしているブロックされていない攻撃クリーチャー1体
cast-returned-web-slinging = あなたがコントロールしているタップ状態のクリーチャー1体
cast-returned-beam-me-up = あなたがコントロールしているクリーチャー1体
cast-return-to-hand = { $what }をオーナーの手札に戻す
# A cost and what it does ("{3} (cast face down as a 2/2 creature)").
cast-cost-with-note = { $cost }（{ $note }）
# A keyword's alternative cost as a choice. $keyword is a cast-keyword
# message (lowercase inside a sentence).
cast-keyword-required = { $keyword }・コスト{ $cost }で唱えている
cast-keyword-face-down = { $cost }で裏向きに唱える（{ $keyword }：{ $what }）
cast-keyword-instead = マナ・コストではなく{ $keyword }{ $cost }
cast-keyword-instead-note = マナ・コストではなく{ $keyword }{ $cost }（{ $note }）
# Costs paid as it's cast (lowercase: shown capitalized as a prompt).
cast-casualty = 犠牲{ $count }：パワーが{ $count }以上のクリーチャー1体を生け贄に捧げてもよい（コピーされる）
cast-casualty-x = 犠牲X：パワーがX以上のクリーチャー1体を生け贄に捧げてもよい（コピーされる）
cast-conspire = 共謀：これと共通の色を持つアンタップ状態のクリーチャー2体をタップしてもよい（コピーされる）
cast-teamwork = チームワーク{ $count }：パワーの合計が{ $count }以上になるようにクリーチャーをタップしてもよい
cast-improvise = 即席：アーティファクト1つをタップするごとに{"{"}1{"}"}を支払う（任意）
cast-convoke = 召集：クリーチャー1体をタップするごとに{"{"}1{"}"}かそのクリーチャーの色のマナ1点を支払う（任意）
cast-delve = 探査：あなたの墓地からカード1枚を追放するごとに{"{"}1{"}"}を支払う（任意）
cast-harmonize = あなたがコントロールしているアンタップ状態のクリーチャー1体をタップして、そのパワーに等しい分だけコストを減らしてもよい

## What a cost asks the client to choose (queries::CostChoice), in
## lowercase: a prompt shows it capitalized. $what is the objects in words.

cost-choice-choose = { $what }1つを選ぶ
cost-choice-choose-creature-type = クリーチャー・タイプ1つを選ぶ
cost-choice-exile-exactly = { $what }{ $count }つを追放する
cost-choice-exile-at-least = { $what }{ $count }つ以上を追放する
cost-choice-exile-up-to = 最大{ $count }つの{ $what }を追放する
cost-choice-exile-any-number = 望む数の{ $what }を追放する
# A cost and a requirement of what it names together ($condition).
cost-choice-with-condition = { $cost }（{ $condition }）
cost-choice-with-total-mana-value = { $cost }（マナ総量の合計が{ $value }）
cost-choice-sacrifice = { $what }1つを生け贄に捧げる
cost-choice-sacrifice-some-of-these = これらのパーマネントのうち{ $count }つを生け贄に捧げる
cost-choice-sacrifice-exactly = { $what }{ $count }つを生け贄に捧げる
cost-choice-sacrifice-at-least = { $what }{ $count }つ以上を生け贄に捧げる
cost-choice-sacrifice-or-pay = { $what }1つを生け贄に捧げるか、{ $mana }を支払う
cost-choice-behold-or-pay = { $what }1つを誇示するか、{ $mana }を支払う
cost-choice-discard-a-card = カード1枚を捨てる
cost-choice-discard-x = カードX枚を捨てる
cost-choice-discard-x-matching = { $what }X枚を捨てる
cost-choice-discard-count = { $what }{ $count }枚を捨てる
cost-choice-discard-count-same-name = 同じ名前を持つ{ $what }{ $count }枚を捨てる
cost-choice-exile-x = { $what }X枚を追放する
cost-choice-sacrifice-x = { $what }X個を生け贄に捧げる
cost-choice-discard = { $what }1枚を捨てる
cost-choice-tap = アンタップ状態の{ $what }{ $count }つをタップする
cost-choice-tap-sharing-a-creature-type = クリーチャー・タイプを共有するアンタップ状態の{ $what }{ $count }つをタップする
cost-choice-unattach = { $what }1つをはずす
cost-choice-return = { $what }1つをオーナーの手札に戻す
cost-choice-return-x = { $what }X個をオーナーの手札に戻す
cost-choice-return-count = { $what }{ $count }つをオーナーの手札に戻す
cost-choice-put-into-graveyard = { $what }1つをオーナーの墓地に置く
cost-choice-put-into-graveyard-count = { $what }{ $count }つをオーナーの墓地に置く
cost-choice-put-on-top = { $what }1つをオーナーのライブラリーの一番上に置く
cost-choice-put-on-top-count = { $what }{ $count }つをオーナーのライブラリーの一番上に置く
cost-choice-put-on-bottom = { $what }1つをオーナーのライブラリーの一番下に置く
cost-choice-put-on-bottom-count = { $what }{ $count }つをオーナーのライブラリーの一番下に置く
cost-choice-tap-x = アンタップ状態の{ $what }X個をタップする
cost-choice-tap-any-number = アンタップ状態の{ $what }を望む数タップする
cost-choice-tap-total-power = パワーの合計が{ $power }以上になるように、アンタップ状態の{ $what }を望む数タップする
cost-choice-tap-or-pay = アンタップ状態の{ $what }1つをタップするか、{ $mana }を支払う
cost-choice-crew = 搭乗{ $count }：パワーの合計が{ $count }以上になるように他のクリーチャーをタップする
cost-choice-saddle = 騎乗{ $count }：パワーの合計が{ $count }以上になるように他のクリーチャーをタップする
cost-choice-reveal = あなたの手札から{ $what }1枚を公開する
cost-choice-reveal-count = あなたの手札から{ $what }{ $count }枚を公開する
cost-choice-reveal-count-sharing-a-color = あなたの手札から共通の色を持つ{ $what }{ $count }枚を公開する
cost-choice-exile = { $what }1つを追放する
cost-choice-exile-or-pay = { $what }{ $count }つを追放するか、{ $mana }を支払う
cost-choice-discard-or-pay = { $what }1枚を捨てるか、{ $mana }を支払う
cost-choice-discard-or-life = { $what }1枚を捨てるか、{ $life }点のライフを支払う
cost-choice-sacrifice-or-discard = { $sacrifice }1つを生け贄に捧げるか、{ $discard }1枚を捨てる
cost-choice-behold = { $what }{ $count }つを誇示する
cost-choice-behold-and-exile = { $what }{ $count }つを誇示し、それを追放する
cost-choice-forage = 食料集め：あなたの墓地からカード3枚を追放するか、食物1つを生け贄に捧げる
cost-choice-forage-or-pay = 食料集め（あなたの墓地からカード3枚を追放するか、食物1つを生け贄に捧げる）をするか、{ $mana }を支払う
cost-choice-collect-evidence = 証拠収集{ $count }：あなたの墓地から、マナ総量の合計が{ $count }以上になるようにカードを追放する
cost-choice-collect-evidence-x = 証拠収集X：あなたの墓地から、マナ総量の合計がX以上になるようにカードを追放する（Xはその呪文の対象のマナ総量の合計）
cost-choice-blight = 荒廃{ $count }：あなたがコントロールしているクリーチャー1体の上に-1/-1カウンター{ $count }個を置く
cost-choice-blight-x = 荒廃X：あなたがコントロールしているクリーチャー1体の上に-1/-1カウンターX個を置く
cost-choice-blight-or-pay = 荒廃{ $count }を行うか、{ $mana }を支払う
cost-choice-waterbend = 水操り{ $mana }：アーティファクトやクリーチャー1つをタップするごとに{"{"}1{"}"}を支払う（任意）
cost-choice-tap-for-mana = あなたがコントロールしているアンタップ状態のクリーチャー1体をタップするごとに{"{"}1{"}"}を支払う（任意）
# $counters is counters in words ("2 +1/+1 counters", "a counter").
cost-choice-remove-counters = { $what }の中から{ $counters }を取り除く
cost-choice-remove-counters-from-one = { $what }1つから{ $counters }を取り除く
cost-choice-counters = カウンター{ $count }個
cost-choice-x-counters-of-kind = { $counter }カウンターX個
cost-choice-x-counters = カウンターX個
# One of the counters a cost may remove: its kind and its permanent.
cost-choice-counter-from = { $name }の{ $counter }カウンター
# The answer once the objects are picked.
cost-choice-done-crew = 搭乗
cost-choice-done-saddle = 騎乗
cost-choice-done-teamwork = チームワーク
cost-choice-done-sacrifice = 生け贄に捧げる
cost-choice-done-exile = 追放する
cost-choice-done-tap = タップする
cost-choice-done-collect-evidence = 証拠収集
cost-choice-done = 決定
# The answer that picks nothing.
cost-choice-skip-teamwork = チームワークを使わない
cost-choice-skip-exile = 追放しない
cost-choice-skip-tap = タップしない
cost-choice-skip-conspire = 共謀しない
cost-choice-skip-offering = 生け贄に捧げない
cost-choice-skip-casualty = 生け贄に捧げない
cost-choice-skip-harmonize = クリーチャーをタップしない
cost-choice-pay-instead = 代わりに{ $mana }を支払う
cost-choice-pay-life-instead = 代わりに{ $life }点のライフを支払う
cost-choice-pay-with-mana = マナで支払う

## Targets (queries::target_options).

# $target is the target in words, with its number.
targets-prompt = { $target }を選ぶ
# "Any target" in a prompt to choose one.
targets-a-target = 対象1つ
targets-none-one = 対象なし
targets-none-several = 対象なし
# Rule 601.2d: a total divided among up to $count targets.
targets-at-most = 最大{ $count }つの対象
targets-exactly = ちょうど{ $count }つの対象
targets-no-legal = 適正な対象がない
targets-only-legal = 適正な対象は{ $count }つしかない
targets-must-include = { $what }を少なくとも1つ

## Abilities (queries::abilities).

# Rule 118.9: a cost that may be paid rather than the ability's.
abilities-alternative = そのコストではなく{ $cost }を支払う
abilities-mana-prompt = どのマナを加える？
abilities-cost-label = { $costs }

## Special actions (rule 116.2).

special-action = { $source }：{ $cost }を支払う
special-action-costs = { $source }: { $cost }
special-stop-delayed-trigger = その遅延誘発型能力を誘発させない
special-end-effect = その効果を終わらせる
special-ignore-effect = ターン終了時までその効果を無視する
special-unlock = { $door }を開放する { $cost }
special-companion = { $card }を手札に加える { $cost }
special-suspend = { $card }を待機する：{ $count }—{ $cost }
special-face-up-mana-cost = そのマナ・コスト{ $cost }で表向きにする
special-face-up-morph = 表向きにする：変異{ $cost }
special-face-up-morph-reveal = 表向きにする：変異—{ $what }を公開する
special-face-up-morph-costs = 表向きにする：変異—{ $costs }
special-face-up-megamorph = 表向きにする：大変異{ $cost }
special-face-up-disguise = 表向きにする：変装{ $cost }

## Paying mana (queries::auto_payment).

auto-pay-too-many-ways = 支払い方が多すぎる。マナ源を手動で選ぶこと
auto-pay-no-way = 支払う方法がない

## Playing cards (queries::playable_cards).

play-land = { $card }をプレイする
play-cast = { $card }を唱える
play-cast-disturb = 降霊で{ $card }を唱える
play-cast-converted = 隠されし真の姿で{ $card }を唱える
play-cast-cleave = 切除で{ $card }を唱える
play-cast-overload = 超過で{ $card }を唱える
play-cast-fused = { $card }を融合して唱える
play-cast-bestow = { $card }を授与で唱える
play-cast-mutate = { $card }を変容で唱える
play-land-plays-any = このターン、土地を望む数プレイできる
play-land-plays-left = { $count ->
    [0] このターン、もう土地をプレイできない
   *[other] このターン、あと{ $count }回土地をプレイできる
}

## Attacking (queries::attack_options).

# Rule 702.154a: $name is the attacking creature.
enlist-label = 徴募
enlist-prompt = { $count ->
    [one] { $name }が徴募するクリーチャー1体を選ぶ
   *[other] { $name }が徴募するクリーチャーを最大{ $count }体選ぶ（徴募1つにつき1体）
}
enlist-detail = { $name }が攻撃するに際しそれをタップする。{ $name }はターン終了時まで+X/+0の修整を受ける。Xはそのクリーチャーのパワーである。
exert-label = 消耗
exert-detail = { $name }が攻撃するに際し消耗させる。それはあなたの次のアンタップ・ステップの間にアンタップしない。
band-prompt = バンドを組んで攻撃するクリーチャーを選ぶ
band-detail = そのうちの1体をブロックしたクリーチャーは、そのすべてをブロックする。バンドを持つクリーチャーをブロックしたクリーチャーの戦闘ダメージはあなたが割り振る。
band-confirm = バンドを組んで攻撃
band-decline = { $bands ->
    [0] バンドを組まない
   *[other] 他のバンドを組まない
}
cost-choice-exile-paying-its-mana-cost = { $what }1つを追放し、そのマナ・コストを支払う
