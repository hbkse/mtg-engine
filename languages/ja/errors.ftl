# Why an action is refused (InvalidAction and its reasons).
#
# $player, $expected: a player as the engine names it ("P1"). $object: an
# object id ("#12"). $card, $source: an object's name (a card's, in the
# language's), or a face-down object's words (errors-face-down-*).
# $reason: another message of this file, the reason in words.

## The refusals (crates/core/src/error.rs).

errors-game-over = ゲームは終了しています
errors-no-such-player = プレイヤー{ $player }は存在しません
errors-player-not-in-game = { $player }はすでにゲームに参加していません
errors-no-priority = { $player }は優先権を持っていません
# $decision: the pending decision in words (decision-named-*).
errors-decision-pending = 未解決の選択があります：{ $decision }
errors-no-decision-pending = その種類の選択は求められていません
errors-wrong-player = { $player }は行動すべきプレイヤーではありません（行動するのは{ $expected }です）
errors-no-such-object = オブジェクト{ $object }は存在しません
errors-wrong-zone = { $object }は必要な領域にありません
errors-not-controller = { $player }は{ $object }をコントロールしていません
errors-not-a-land = { $object }は土地ではありません
errors-cannot-cast-land = { $object }は土地です。土地は唱えるのではなくプレイします
errors-land-limit-reached = このターンすでに土地をプレイしています
errors-sorcery-timing = あなたのメイン・フェイズの間でスタックが空のときにのみ行えます
errors-cannot-pay-cost = コストを支払えません：{ $reason }
errors-unexpected-x = Xが{ $x }ですが、コストにXがありません
errors-wrong-target-count = 対象は{ $expected }つ必要ですが、{ $got }つ指定されました
# $number: the target's position, from 1. $target: an object id, a player, or
# "no target" (target-none).
errors-illegal-target = { $number }番目の対象（{ $target }）は不正です
errors-no-such-activated-ability = { $object }にはインデックス{ $index }の起動型能力がありません
errors-already-tapped = { $object }はすでにタップ状態です
errors-summoning-sick = { $object }は召喚酔いの状態です
errors-illegal-attacker = { $object }は攻撃できません：{ $reason }
errors-illegal-blocker = { $object }はブロックできません：{ $reason }
errors-invalid-choice = 不正な選択です：{ $reason }
# $choice: the replacement-order choice's number.
errors-invalid-replacement-order = 選択{ $choice }の置換の順番が不正です：{ $reason }
errors-loyalty-already-activated = このターン、{ $object }の忠誠度能力はすでに起動されています
errors-not-enough-loyalty = { $object }の忠誠度が足りません
errors-missing-cards = ゲームに{ $cards }のカード定義がありません。ゲームのカードに追加してからもう一度試してください

## A face-down object as a reason names it (rule 708.2).

errors-face-down-spell = 裏向きの呪文
errors-face-down-creature = 裏向きのクリーチャー
errors-face-down-land = 裏向きの土地
errors-face-down-card = 裏向きのカード

## Paying mana (mana.rs).

# $kind: a mana type in words (color-*).
errors-mana-short-of-type = { $kind }マナがあと{ $needed }点必要です
errors-mana-short-generic = コストの不特定マナの部分にマナがあと{ $needed }点必要です
errors-mana-short-snow = 氷雪の発生源からのマナがあと{ $needed }点必要です
errors-mana-short-x = Xに支払えるマナがあと{ $needed }点必要です
# $symbols: hybrid mana symbols ("{R/W}{C/U}").
errors-mana-short-hybrid = { $symbols }に支払うマナが足りません
# $position: a mana unit's position in the pool, from 0.
errors-mana-no-such-unit = マナ・プールの位置{ $position }にマナがありません（または2回選ばれています）
errors-mana-unusable = マナ・プールの位置{ $position }のマナはこれに使えません
errors-mana-wrong-amount = コスト{ $needed }に対して{ $chosen }点のマナが選ばれました
# $shortfall: errors-mana-short-*.
errors-mana-chosen-short = 選んだマナではコストを支払えません：{ $shortfall }

## Reasons.
## Keyword abilities and actions (mechanics/).

errors-no-blitz = { $card }は疾駆を持っていません
errors-no-dash = { $card }は疾駆を持っていません
errors-no-casualty = その呪文は犠牲を持っていません
errors-casualty-too-many = 犠牲のコストは最大{ $count }つです（それぞれクリーチャー1体）
errors-casualty-twice = 1体のクリーチャーは1回しか生け贄に捧げられません
errors-casualty-not-creature = 犠牲：あなたがコントロールしているクリーチャー1体を生け贄に捧げてください
errors-casualty-power = 犠牲{ $n }：あなたがコントロールしているパワーが{ $n }以上のクリーチャー1体を生け贄に捧げてください
errors-collect-evidence-card = { $object }は証拠収集のために追放できません
errors-collect-evidence-total = 証拠収集{ $n }：追放したカードのマナ総量の合計は{ $total }しかありません
errors-no-conspire = その呪文は共謀を持っていません
errors-conspire-once = 共謀はそれぞれ1回だけ支払えます
errors-conspire-creatures = 共謀：それと共通の色を持つ、あなたがコントロールしているアンタップ状態のクリーチャー2体をタップしてください
# $keyword: "crew" or "saddle" (rules 702.122a / 702.171a), a selector.
errors-crew-creature = { $keyword ->
    [saddle] { $object }はそれの騎乗に使えません
   *[crew] { $object }はそれの搭乗に使えません
}
errors-crew-power = { $keyword ->
    [saddle] 騎乗{ $n }にはパワーの合計{ $n }が必要です
   *[crew] 搭乗{ $n }にはパワーの合計{ $n }が必要です
}
errors-sacrifice-this-way = { $object }はこの方法で生け贄に捧げられません（または2回選ばれています）
errors-no-back-face = { $card }には唱えられる第2面がありません
errors-no-back-face-to-play = { $card }には土地としてプレイできる第2面がありません
errors-cant-cast-transformed = { $card }は変身した状態で唱えられません
errors-enlist-not-attacking = 徴募：攻撃クリーチャーとして選ばれたクリーチャーだけが徴募できます
errors-enlist-instances = 徴募：徴募1つにつきクリーチャー1体です（ルール702.154d）
errors-enlist-twice = 徴募：1体のクリーチャーは1回しかタップできません
errors-band-not-attacking = バンド:攻撃クリーチャーに選ばれたクリーチャーだけがバンドを組める
errors-band-twice = バンド:1体のクリーチャーが加われるバンドは1つだけ
errors-band-target = バンド:1つのバンドのクリーチャーはすべて同じプレイヤー、プレインズウォーカー、バトルを攻撃する
errors-band-illegal = バンド:これらのクリーチャーではバンドを組めない
errors-exert-not-attacking = 消耗：攻撃クリーチャーとして指定されたクリーチャーだけが攻撃に際し消耗できます
errors-exert-twice = 消耗：1体のクリーチャーは攻撃に際し1回しか消耗できません
errors-exert-cant = 消耗：このクリーチャーは攻撃に際し消耗できません
errors-enlist-attacker = 徴募：攻撃クリーチャーとして選ばれたクリーチャーはタップできません
errors-enlist-creature = 徴募：それ以外の、あなたがコントロールしている攻撃していないアンタップ状態のクリーチャーのうち、速攻を持つかターン開始時からあなたがコントロールし続けているもの1体をタップしてください
errors-enlist-tapped = 徴募：タップするクリーチャーはすでにタップ状態です
errors-no-alternative-ability-cost = 現在、この能力のコストを別の方法で支払えるようにするものはありません
errors-no-evoke = このカードは想起を持っていません
errors-no-mana-cost = { $card }にはマナ・コストがないため、支払えません
errors-cost-names-the-spell = { $card }はコストの支払い中スタックにあるため、そのコストの支払いに使えません
errors-gone-for-mana = { $card }はすでにマナのために支払われたため、これの支払いには使えません
errors-cant-cast-face-down = { $card }はその方法では裏向きに唱えられません
errors-no-morph-cost = それには変異コストがありません
errors-no-disguise-cost = それには変装コストがありません
errors-face-up-not-for-mana-cost = それはマナ・コストで表向きにできません
errors-face-up-which-cost = 変異コストか変装コスト、またはマナ・コストを支払って表向きにしてください
errors-not-face-down = 裏向きのパーマネントではありません
errors-not-your-permanent = あなたはそのパーマネントをコントロールしていません
errors-cant-turn-face-up = それは表向きにできません
errors-cost-has-no-x = そのコストにXはありません
errors-face-up-only-cost = パーマネントを表向きにするにはそのコストだけが必要です
errors-flashback-instant-sorcery = フラッシュバックで唱えられるのはインスタントとソーサリーの呪文だけです
errors-no-flashback = { $card }はフラッシュバックを持っていません
errors-forage-name = 食料集め：あなたの墓地にあるカード3枚か、あなたがコントロールしている食物1つを指定してください
errors-forage-food = 食料集め：あなたがコントロールしている食物1つを生け贄に捧げてください
errors-forage-exile = 食料集め：あなたの墓地からカード3枚を追放してください
errors-no-foretell = { $card }は予顕能力を持っていません
errors-foretell-turn = カードはそのオーナーのターンの間にのみ予顕できます
errors-foretell-only-cost = 予顕に必要なのは{"{"}2{"}"}だけです
errors-no-foretell-cost = { $card }には予顕コストがありません
errors-no-gift = この呪文は贈呈を持っていません
errors-gift-opponent = 贈呈は対戦相手に約束します
errors-gift-one-opponent = 贈呈は対戦相手1人に約束します
errors-no-assist = この呪文は助力を持っていません
errors-assist-another-player = 助力は他のプレイヤー1人に求めます
errors-assist-no-generic = コストに手伝える不特定マナがありません
errors-assist-mana-later = 助力を使うなら、あなたのマナは他のプレイヤーの後に支払います
errors-assist-only-mana = これはマナでしか支払えません
errors-assist-amount = 1点から{ $max }点までのマナを支払うか、断ってください
errors-no-harmonize = { $card }は協和を持っていません
errors-no-freerunning = この呪文はフリーランニングを持っていません
errors-freerunning-condition = このターン、あなたがコントロールしていた暗殺者がプレイヤーに戦闘ダメージを与えていません
errors-no-escape = { $card }は脱出を持っていません
errors-no-beam-me-up = { $card }はビーム・ミー・アップを持っていません
errors-beam-me-up-instant-sorcery = ビーム・ミー・アップで唱えられるのはインスタント呪文とソーサリー呪文だけです
errors-no-disturb = { $card }は変身して唱えるための降霊を持っていません
errors-no-more-than-meets-the-eye = { $card }は転換して唱えるための隠されし真の姿を持っていません
errors-no-cleave = { $card }には切除コストがありません
errors-cant-fuse = { $card }は融合を持つ分割カードとして、オーナーの手札からしか融合して唱えられません
errors-no-overload = { $card }には超過コストがありません
errors-harmonize-not-paid = 協和のためにクリーチャーをタップするのは協和コストを支払うときだけです
errors-harmonize-mana = 協和のためにタップしたクリーチャーをマナのためにタップすることはできません
errors-harmonize-creature = 協和では、あなたがコントロールしているアンタップ状態のクリーチャーをタップします
errors-harmonize-one = 協和でタップできるクリーチャーは最大1体です
errors-no-impending = このカードは予兆を持っていません
errors-no-bestow = このカードは授与能力を持っていません
errors-no-mutate = このカードは変容能力を持っていません
errors-no-emerge = この呪文は現出を持っていません
errors-emerge-not-paid = 現出コストを支払うときにのみ、現出のためにパーマネントを生け贄に捧げます
errors-emerge-sacrifice = 現出ではあなたがコントロールするクリーチャーを生け贄に捧げます
errors-emerge-one = 現出ではクリーチャーをちょうど1体生け贄に捧げます
errors-only-chosen-color = この能力は選ばれた色のマナでしか支払えません
errors-x-colors = Xはその色のマナでは支払えません
errors-splice-once = 1枚のカードは1つの呪文に一度しか連繋できません
errors-cant-splice = { $card }はこの呪文に連繋できません
errors-offering-one = 献身ではパーマネントを1つ生け贄に捧げます
errors-offering-sacrifice = そのパーマネントはこの呪文の献身のために生け贄に捧げられません
errors-mill-cost = { $count ->
    [one] あなたのライブラリーに切削するカードがありません
   *[other] あなたのライブラリーのカードが切削する{ $count }枚に足りません
}
errors-no-inset-spell = { $card }には出来事も前兆もありません
errors-no-such-kicker = { $card }にはそのようなキッカーはありません
errors-kicker-once = キッカーは1回だけ支払えます
errors-no-mayhem = { $card }には騒乱コストがありません
errors-shield-division-total = 軽減するダメージ1点につき1回、合計{ $amount }回発生源を選んでください
errors-shield-division-source = そのダメージの発生源だけを選んでください
errors-shield-division-too-much = 発生源が、それが与えるダメージより多く選ばれています
errors-shield-recipients-total = ダメージ1点につき1回、合計{ $amount }回プレイヤーやパーマネントを選んでください
errors-shield-recipients-recipient = そのダメージが与えられるプレイヤーとパーマネントだけを選んでください
errors-shield-recipients-too-much = プレイヤーかパーマネントが、それに与えられるダメージより多く選ばれています
errors-not-keyword-alternative-cost = キーワードの代替コストではありません
errors-alternative-cost-offered = その代替コストは、それを提示する効果の解決中にのみ支払えます
errors-cast-only-for-named-cost = その効果では、それが指定するコストでのみ唱えられます
# $what: errors-return-sneak, errors-return-web-slinging or errors-return-beam-me-up.
errors-return-to-hand = { $what }をオーナーの手札に戻してください
errors-return-sneak = あなたがコントロールしているブロックされていない攻撃クリーチャー1体
errors-return-web-slinging = あなたがコントロールしているタップ状態のクリーチャー1体
errors-return-beam-me-up = あなたがコントロールしていて転送できるクリーチャー1体
errors-no-such-offspring = { $card }にはそのような後見能力はありません
errors-offspring-once = 後見コストは1回だけ支払えます
errors-no-buyback = この呪文にはバイバック・コストがない
errors-no-mana-player-choice = そのマナ能力はそのプレイヤーのためにマナを加えられない
errors-no-mana-object-choice = そのマナ能力はそれらを選べない
errors-no-such-replicate = { $card }にはその複製コストがない
errors-no-such-repeatable-cost = { $card }にはその追加コストがない
errors-repeatable-cost-once = 各追加コストは1回だけ指定する。回数で複数回支払う
errors-replicate-once = 各複製コストは1回だけ指定する。回数で複数回支払う
errors-no-plot = { $card }は計画能力を持っていません
errors-plot-abilities = { $card }は計画能力を{ $count }つ持っています
errors-plot-only-mana = 計画に必要なのはマナ（とファイレクシア・シンボルのためのライフ）だけです
errors-no-suspend = { $card }は待機能力を持っていません
errors-suspend-only-mana = 待機に必要なのはマナ（とファイレクシア・シンボルのためのライフ）だけです
errors-suspend-x-zero = 待機のXは0にできません
errors-no-prototype = { $card }は試作を持っていません
errors-not-split-card = { $card }は分割カードではありません
errors-choose-half = どちらの半分を唱えるか選んでください（ルール709.3）
errors-not-room = 部屋・パーマネントではありません
errors-unlock-timing = ドアを開放できるのは、あなたのターンのメイン・フェイズの間でスタックが空のときだけです（ルール116.2m）
errors-no-companion = ゲームの外部に相棒がありません（ルール702.139a）
errors-no-card-outside-game = ゲームの外部にそのカードはありません（ルール400.11b）
errors-companion-timing = 相棒を手札に加えられるのは、ソーサリーを唱えられるときだけです（ルール116.2g）
errors-companion-only-cost = 相棒を手札に加えるコストは{3}だけです
errors-not-locked-door = あなたがコントロールしている部屋の施錠されているドアではありません
errors-unlock-only-cost = ドアを開放するにはその開放コストだけが必要です
errors-sneak-timing = 潜入はあなたのブロック・クリーチャー指定ステップの間にのみ使えます
errors-no-such-sneak = この呪文にはそのような潜入能力はありません
errors-teamwork-once = チームワークコストは1回だけ支払えます
errors-no-teamwork = その呪文はチームワークを持っていません
errors-teamwork-creature = { $object }はチームワークのためにタップできません
errors-teamwork-power = チームワーク{ $n }にはパワーの合計が{ $n }のクリーチャーが必要です
errors-no-warp = { $card }はワープを持っていません
errors-no-web-slinging = この呪文はウェブ・スリングを持っていません
## Modes (rule 700.2).

errors-not-modal = モードを持つ呪文ではありません
errors-modes-in-order = 選んだモードを書かれている順番で指定してください
errors-no-such-mode = そのようなモードはありません
errors-mode-twice = 同じモードを2回選ぶことはできません
errors-pawprint-budget = 合計{ $budget }個までの{"{"}P{"}"}分のモードを選んでください
errors-choose-one-mode = `mode`でモードを1つ選んでください
errors-choose-n-modes = モードを{ $n }つ選んでください
errors-choose-modes-range = モードを{ $min }つから{ $max }つ選んでください
errors-choose-modes-with-modes = `modes`でモードを選んでください
errors-choose-several-modes = モードを複数選んでください（`modes`）
errors-choose-a-mode = モードを1つ選んでください
## The game's start (rule 103).

errors-begin-on-battlefield = { $object }はゲームを戦場で開始できません
errors-not-a-mulligan-choice = マリガンを決める代わりに使えるカードを手札から1枚選んでください
errors-no-more-mulligans = これ以上マリガンできません：初期手札が0枚になります
## Replacement order (rule 616.1e).

errors-replacement-order-twice = その選択に順番が2回指定されています
errors-no-replacement-choice = その行動ではそのような置換の順番の選択は生じていません
errors-replacement-order-permutation = 順番にはその選択の各効果を1回ずつ並べてください
## Choices.

errors-choose-exactly-one-candidate = 候補からちょうど1つを選んでください
errors-choose-exactly = 異なる候補をちょうど{ $count }つ選んでください
## Tapping or exiling to pay (convoke 702.51, improvise 702.126, delve 702.66, waterbend 701.67).

errors-tap-pay-once = 各オブジェクトは1回しか支払いに使えません
# $way: "improvise", "waterbend", "convoke" or "delve", a selector.
errors-tap-pay-too-many = { $way ->
    [improvise] 即席に指定したパーマネントが、支払える不特定マナより多すぎます
    [delve] 探査に指定したパーマネントが、支払える不特定マナより多すぎます
    [convoke] 召集に指定したパーマネントが、支払える不特定マナより多すぎます
   *[waterbend] 水操りに指定したパーマネントが、支払える不特定マナより多すぎます
}
errors-cant-tap-for = { $way ->
    [improvise] { $object }は即席のためにタップできません
    [convoke] { $object }は召集のためにタップできません
   *[waterbend] { $object }は水操りのためにタップできません
}
errors-no-convoke = この呪文は召集を持っていません
errors-no-improvise = この呪文は即席を持っていません
errors-no-delve = この呪文は探査を持っていません
errors-no-waterbend-to-tap = この呪文にはタップによって支払う水操りコストがありません
errors-not-in-graveyard = { $object }はあなたの墓地にありません
errors-tap-too-many-creatures = タップしたクリーチャーが、支払えるマナより多すぎます
errors-no-waterbend-ability = この能力には水操りコストがありません
errors-tapped-for-tap-symbol = { $card }はこのコストの{"{"}T{"}"}のためにタップされます
errors-cant-tap-to-pay = { $object }はこの支払いのためにタップできません
errors-more-creatures-than-mana = 起動コストのマナよりクリーチャーが多すぎます
errors-only-mana = このコストはマナでのみ支払えます
errors-not-waterbend-cost = これは水操りコストではありません
## Targets (rule 115).

errors-targets-at-random = 対象は無作為に選ばれます。対象を指定しないでください
errors-no-random-target = 無作為に選べる適正な対象がありません
errors-targets-not-together = それらの対象を同時に選ぶことはできません
# $rule: what the targets must satisfy together (together-*).
errors-targets-not-together-because = それらの対象を同時に選ぶことはできません（{ $rule }）
errors-must-target = 可能なら、{ $what }を少なくとも1つ対象に選ばなければならない
# $options: the modes that can be chosen (options-*).
errors-choose-mode-of = モードを選んでください：{ $options }
errors-replacement-order-nested = 置換の順番を別の置換の順番で包むことはできません
errors-choose-one-of-modes = モードから1つを選んでください：{ $options }
errors-opponent-chooses-mode = この呪文のモードは対戦相手が選びます（ルール700.2e）
errors-chosen-player-chooses-mana = そのマナは、それが加えられるプレイヤーが選びます（ルール605.3a、106.4）
errors-opponent-chooses-target = その対象は対戦相手が選びます（ルール601.2c、602.2b）
errors-no-opponents-choice-target = 対戦相手が選べる対象がない
errors-spell-no-mode = その呪文にはモードがありません
## The turn (rules 500-514).

errors-cant-untap = { $object }はこのステップにアンタップできません
errors-chosen-twice = { $object }が2回選ばれています
errors-untap-limit = 効果がアンタップを認める数を超えています
errors-untap-all = タップ状態のままにしてよいものを除き、アンタップできるパーマネントはすべてアンタップします
errors-choose-exactly-cards = カードをちょうど{ $count }枚選んでください
errors-not-in-hand = { $object }はあなたの手札にありません
## Choices as a permanent enters (rules 614.12, 607.2, 303.4f, 707).

errors-aura-choose-one = オーラがエンチャントするオブジェクトをちょうど1つ選んでください
errors-aura-cant-enchant = そのオーラは{ $object }をエンチャントできません
errors-copy-choose-one = コピーする候補を1つ選ぶか、何も選ばないでください
errors-choose-one-candidate = 候補から1つを選んでください
errors-cant-be-chosen = { $object }は選べません
errors-exile-this-way = { $object }はこの方法で追放できません（または2回選ばれています）
errors-exile-up-to = 最大{ $max }つまで追放してください
errors-exile-at-least = 少なくとも{ $min }つ追放してください
# $players: the players, as an "or" list.
errors-choose-player-among = { $players }の中からプレイヤーを選んでください
errors-pay-life-or-tapped = ライフを支払うなら1、タップ状態で戦場に出すなら0を選んでください
errors-need-life = 支払うには{ $life }点のライフが必要です
errors-no-commander = 統率者がいないため、その固有色を参照するコストは支払えません
errors-opponent-cant-gain-life = 対戦相手がライフを得られないため、対戦相手にライフを得させるコストは支払えません
errors-need-energy = 支払うには{ $count }個のエネルギーが必要です
errors-nothing-to-unattach = はずすことができるものがありません
errors-name-unattach = はずすものを1つ指定してください
errors-may-enter-tapped = タップ状態で戦場に出すなら1、そうしないなら0を選んでください
errors-behold-or-tapped = 誇示するなら1、タップ状態で戦場に出すなら0を選んでください
errors-nothing-to-behold = 誇示するものがありません
errors-riot-answer = +1/+1カウンターなら1、速攻なら0を選んでください
errors-tribute-answer = カウンターを置く（貢納する）なら1、置かないなら0で答えてください
errors-unleash-answer = +1/+1カウンターなら1、なしなら0を選んでください
errors-attack-target-answer = 攻撃できるもののうち1つを選んでください
errors-counter-choice = 提示されたカウンターの種類から1つを選んでください
errors-choose-number-range = { $min }から{ $max }までの数を選んでください
errors-odd-even-answer = 偶数なら0、奇数なら1を選んでください
errors-choose-life-amount = 支払うライフの量を選んでください
errors-cant-pay-life = { $life }点のライフを支払えません
errors-pay-only-color = これは{ $mana }のマナでしか支払えません
errors-pay-how-many-times = 何回支払うか（1回以上）を指定するか、支払わないでください
errors-choose-option-range = 0から{ $max }までの選択肢を選んでください
# $options: the names or types offered, as an "or" list.
errors-choose-one-of = { $options }から1つを選んでください
# $name: what the player answered, as they wrote it.
errors-not-card-type = 「{ $name }」はカード・タイプではありません
errors-not-basic-land-type = 「{ $name }」は基本土地タイプではありません
errors-not-land-type = 「{ $name }」は土地タイプではありません
errors-not-nonbasic-land-type = 「{ $name }」は基本でない土地タイプではありません
errors-not-other-basic-land-type = 「{ $name }」は別の基本土地タイプではありません
errors-not-planeswalker-type = 「{ $name }」はプレインズウォーカー・タイプではありません
errors-not-creature-type-quoted = 「{ $name }」はクリーチャー・タイプではありません
errors-choose-color-index = 色を選んでください（0～4）
errors-choose-another-color = 1つ目と異なる色を選んでください（0～4）
errors-choose-0-or-1 = 0か1を選んでください
errors-choose-0-to-max = 0から{ $max }までの数を選んでください
errors-choose-non-empty-name = 空でない名前を選んでください
errors-not-card-name = 「{ $name }」はカードの名前ではありません
# $what: errors-a-*-card.
errors-not-name-of = 「{ $name }」は{ $what }の名前ではありません
errors-a-nonland-card = 土地でないカード
errors-a-land-card = 土地・カード
errors-a-creature-card = クリーチャー・カード
errors-a-artifact-card = アーティファクト・カード
errors-a-nonbasic-land-card = 基本でない土地・カード
errors-a-not-basic-land-card = 基本土地・カード以外のカード
errors-a-nonartifact-nonland-card = アーティファクトでも土地でもないカード
errors-a-noncreature-nonland-card = クリーチャーでも土地でもないカード
## Choices while a spell or ability resolves (rule 608.2d).

errors-choose-any-in-hand = あなたの手札から望む枚数のカードを選んでください
errors-choose-among-discarded = 捨てられたカードの中から選んでください
errors-order-all-permanents = パーマネントをすべて並べてください
errors-order-all-cards = カードをすべて並べてください
errors-choose-top-in-order = 一番上に置くカードを順番に選んでください
errors-choose-one-or-none = 候補から1つを選ぶか、何も選ばないでください
errors-behold-one-or-none = 候補から1つを誇示するか、何も誇示しないでください
errors-choose-blight = 荒廃させる、あなたがコントロールしているクリーチャー1体を選んでください
errors-choose-exactly-candidates = 候補からちょうど{ $count }つを選んでください
errors-choose-among-looked-at = 見たカードの中から選んでください
errors-choose-any-candidates = 候補から望む数を選んでください
errors-choose-between-candidates = 候補から{ $min }つ以上{ $max }つ以下を選んでください
errors-choose-up-to-candidates = 候補から最大{ $max }つを選んでください
errors-choose-between-exiled = 追放されたカードから{ $min }枚以上{ $max }枚以下を選んでください
errors-choose-among-candidates = 候補の中から選んでください
# $kind: a card type as a noun for $count objects (type-*).
errors-choose-exactly-of-type = { $kind }をちょうど{ $count }つ選んでください
errors-divide-damage = 候補をちょうど{ $amount }回、ダメージ1点につき1回ずつ並べてください
errors-distribute-counters = 候補をちょうど{ $count }回、カウンター1個につき1回ずつ並べてください
errors-cost-sacrifices-nothing = このコストは何も生け贄に捧げません
errors-name-permanent-to-sacrifice = このコストで生け贄に捧げられるパーマネントを{ $count }つ指定してください
errors-name-evidence = 証拠収集{ $n }のカードを1つのCollectEvidenceで指定してください
errors-name-cards-to-discard = 捨てる、あなたの手札にある異なるカード{ $count }枚を指定してください
errors-cost-no-evidence = このコストは証拠を収集しません
errors-exile-from-graveyard = あなたの墓地から異なるカード{ $count }枚を追放してください
# $object: an object's number.
errors-not-on-battlefield-to-sacrifice = { $object }は生け贄に捧げられる戦場にありません
# $name: what the player answered.
errors-not-creature-type = { $name }はクリーチャー・タイプではありません
# $kind: a creature type.
errors-creature-type-other-than = { $kind }以外のクリーチャー・タイプを選んでください
# $options: the types offered, as an "or" list.
errors-not-one-of = { $name }は{ $options }のいずれでもありません
errors-not-basic-land-type-name = { $name }は基本土地タイプではありません
# $kind: a creature type.
errors-new-type-cant-be = 新しいクリーチャー・タイプを{ $kind }にすることはできません
errors-answer-below = { $options }未満の選択肢を答えてください
errors-choose-a-color = 少なくとも1色を選んでください
errors-number-at-least = { $min }以上の数を選んでください
# $high: the high bid.
errors-bid-more = { $high }点より多く入札するか、0を選んで最高入札を受け入れてください
errors-must-cast = それは唱えられるので、唱えなければなりません
errors-mana-only-from = そのために起動できるのは{ $what }のマナ能力だけです
errors-mana-must-be-spent = それらの能力が生み出すマナは、すべてそれに支払わなければなりません
errors-target-must-change = 対象は他の適正な対象に変更しなければなりません
errors-division-unchanged = 元の割り振りは変更できません：各対象への割り振りは、それぞれ1つの新しい対象に移さなければなりません
errors-choose-with-counters = カウンターが置かれているパーマネントとプレイヤーの中から、それぞれ1回ずつ選んでください
errors-activate-mana-of-these = まだ起動していないパーマネントのうち1つのマナ能力を起動してください
errors-must-activate-mana = 起動できるマナ能力が残っているので、起動しなければなりません
errors-cast-the-copy = 効果が生成したコピーを唱えてください
errors-cast-transformed-not-back = それはモードを持つ両面カードの第2面としてではなく、変身した状態で唱えられます
# $rule: what the chosen objects must satisfy together (together-*).
errors-not-together-because = それらを同時に選ぶことはできません（{ $rule }）
errors-play-offered-land = 提示された土地の1つをプレイしてください
## Combat (rules 506-510).

errors-its-tapped = タップ状態です
errors-battle-cant-attack = バトルは攻撃できません
errors-summoning-sickness = 召喚酔い
errors-has-defender = 防衛を持っています
errors-effect-cant-attack = 効果により攻撃できません
errors-only-some-attack = この戦闘では一部のクリーチャーしか攻撃できません
errors-max-attackers-each-combat = 各戦闘でそれを攻撃できるクリーチャーは{ $max }体までです
errors-max-attackers = 各戦闘でそのように攻撃できるクリーチャーは{ $max }体までです
errors-attack-unless-others = 他に同様のクリーチャーが{ $count }体攻撃しない限り、攻撃できません
errors-attack-alone = 単独でしか攻撃できません
errors-attacks-if-able = 可能なら攻撃します
errors-attacks-if-others-attack = 他のクリーチャーが攻撃しているので、可能なら攻撃します
errors-attacks-that-if-able = 可能ならそれを攻撃します
errors-attack-with-at-least-one = 可能なら少なくとも1体のクリーチャーでそのプレイヤーかそのプレインズウォーカーを攻撃しなければなりません
errors-a-requirement = 強制
# $action: "attack" or "block", a selector.
errors-no-combat-cost = { $action ->
    [block] ブロックするためのコストはありません
   *[attack] 攻撃するためのコストはありません
}
errors-combat-cost-no-part = { $action ->
    [block] ブロックするためのコストにそのような部分はありません
   *[attack] 攻撃するためのコストにそのような部分はありません
}
errors-declared-twice = 2回指定されています
errors-not-creature-on-battlefield = 戦場にあるクリーチャーではありません
errors-dont-control-it = あなたはそれをコントロールしていません
errors-attack-opponent-only = 対戦相手しか攻撃できません
errors-effect-cant-attack-player = 効果によりそのプレイヤーを攻撃できません
errors-not-opponents-planeswalker = 対戦相手のプレインズウォーカーではありません
errors-not-opponents-battle = 対戦相手が守るバトルではありません
errors-effect-cant-attack-that = 効果によりそれを攻撃できません
# $requirement: the requirement disobeyed (errors-attacks-*). $obeyed, $best:
# how many requirements the declaration obeys, and the most any could.
errors-attack-requirements = { $requirement }（ルール508.1d）：攻撃クリーチャーはできるだけ多くの強制に従わなければなりません。従っているのは{ $obeyed }、可能なのは{ $best }です
errors-blocks-twice = その攻撃クリーチャーを2回ブロックしています
errors-blocks-as-proposed = コストを支払うなら提示されたブロックをそのまま指定し、拒否するなら何も指定しないでください
errors-attackers-as-chosen = 選ばれたクリーチャーをそのまま攻撃させるか、攻撃のためのコストを拒否するなら何も指定しないでください
errors-cant-attack-together = それらのクリーチャーが全員で攻撃することはできないか、他のクリーチャーが攻撃しなければなりません
errors-max-blocks = クリーチャーを{ $max }体までしかブロックできません
errors-block-requirements = ブロックはできるだけ多くの強制に従わなければなりません。従っているのは{ $obeyed }、可能なのは{ $best }です（ルール509.1c）
errors-max-blockers = その攻撃クリーチャーは{ $max }体を超えるクリーチャーによってブロックされません
errors-max-blocking-creatures = 各戦闘でブロックできるクリーチャーは{ $max }体までです
errors-menace = その攻撃クリーチャーは威迫を持っているため、2体以上のブロック・クリーチャーが必要です
errors-min-blockers = その攻撃クリーチャーは{ $min }体以上のクリーチャーによってしかブロックされません
errors-all-must-block = その攻撃クリーチャーは、防御プレイヤーがコントロールするすべてのクリーチャーがブロックしない限りブロックされません
errors-block-unless-others = 他に同様のクリーチャーが{ $count }体ブロックしない限り、ブロックできません
errors-assign-exactly = { $total }点ではなく、ちょうど{ $amount }点のダメージを割り振ってください
errors-assign-as-though-unblocked = そのクリーチャーはブロックされていないかのように戦闘ダメージをすべて割り振ります
errors-assign-to-one-creature = その戦闘ダメージはすべて１体のクリーチャーに割り振らなければなりません
# $target: an object id or a player.
errors-listed-twice = { $target }が2回指定されています
errors-not-blocking-or-attacked = { $target }はそれをブロックしておらず、トランプルによる攻撃先でもありません
errors-lethal-before-trample = トランプルで超過分を割り振る前に、{ $object }に致死ダメージ（{ $lethal }点）を割り振らなければなりません
# $needed: damage equal to the planeswalker's loyalty; $object: the planeswalker.
errors-loyalty-before-player = コントローラーに割り振る前に、{ $object }に{ $needed }点のダメージを割り振らなければなりません
errors-battle-cant-block = バトルはブロックできません
errors-effect-cant-block = 効果によりブロックできません
errors-not-attacking-you = そのクリーチャーはあなたを攻撃していません
errors-unblockable = その攻撃クリーチャーはこのターンブロックされません
errors-cant-be-blocked-by-it = その攻撃クリーチャーはそれによってブロックされません
errors-attacker-flying = その攻撃クリーチャーは飛行を持っています
errors-attacker-protection = その攻撃クリーチャーはそれに対するプロテクションを持っています
errors-attacker-intimidate = その攻撃クリーチャーは威嚇を持っています
errors-attacker-fear = その攻撃クリーチャーは畏怖を持っています
errors-attacker-horsemanship = その攻撃クリーチャーは馬術を持っています
# $land: a land the defending player controls that the attacker's landwalk
# names (rule 702.14c).
errors-attacker-landwalk = その攻撃クリーチャーは土地渡りを持っています（{ $land }）
# Rule 702.28b.
errors-shadow = シャドウを持つクリーチャーは、シャドウを持つクリーチャーとの間でのみブロックしたりブロックされたりします
## Casting spells and activating abilities, paying costs (rules 601-602, 118).

errors-split-second = 刹那を持つ呪文がスタックにあります
# $source: what says lands can't be played.
errors-cant-play-lands = 土地をプレイできません（{ $source }）
errors-cant-sacrifice-for-costs = そのパーマネントをこのコストのために生け贄に捧げることはできません（{ $source }）
errors-no-evidence-cost = ここに証拠を収集するコストはありません
errors-same-object-several-costs = 同じオブジェクトで複数のコストを支払うことはできません
errors-cant-be-sacrificed = { $card }は生け贄に捧げられません
errors-tapped-by-tap-symbol = { $card }は{"{"}T{"}"}によってタップされます
errors-not-blightable = { $object }は荒廃させられる、あなたがコントロールしているクリーチャーではありません
errors-name-blight = 荒廃させる、あなたがコントロールしているクリーチャーを指定してください
errors-x-at-most = Xは{ $max }より大きくできません
errors-x-at-least = Xは{ $min }より小さくできません
errors-cant-discard-for-this = { $card }はこのために捨てられません
errors-discard-or-life-not-both = カードを捨てるかライフを支払うかのどちらかです。両方はできません
errors-discard-or-life = 捨てるカードを指定するか、{ $life }点のライフを支払ってください（AdditionalCost::PayLife）
errors-sacrifice-or-discard = 条件に合うパーマネントを生け贄に捧げるか、条件に合うカードを捨ててください
errors-already-untapped = { $card }はすでにアンタップ状態です
errors-cant-become-untapped = { $card }はアンタップ状態になれません
# $mana: a mana cost in symbols ("{2}{U}").
errors-no-secret-type = あなたはそれのためにクリーチャー・タイプを秘密裏に選んでいません
errors-no-secret-player = あなたはそれのためにプレイヤーを秘密裏に選んでいません
errors-name-reveal = 公開する、あなたの手札にあるカードを指定してください
errors-name-exile = 追放するパーマネントを指定してください
errors-cant-exile-for-this = { $object }はこのために追放できません
errors-cant-sacrifice-for-this = { $object }はこのために生け贄に捧げられません
errors-name-sacrifices = 生け贄に捧げるパーマネントを{ $count }つ指定してください
errors-no-card-to-discard = 捨てるカードが手札にありません
errors-life-cant-change = あなたのライフ総量は変化しません
errors-name-return = 戻す、あなたがコントロールしている条件に合うパーマネントを1つ指定してください
errors-name-put-into-graveyard = 墓地に置く、条件に合うカードを{ $count }枚指定してください
errors-cost-no-put-into-graveyard = このコストはカードを墓地に置くことを求めていません
errors-name-exactly-to-tap = タップするパーマネントをちょうど{ $count }つ指定してください
errors-name-at-most-to-tap = タップするパーマネントを最大{ $count }つ指定してください
errors-cant-tap-for-this = { $object }はこのためにタップできません
errors-tap-total-power = タップするパーマネントのパワーの合計は{ $power }以上でなければなりません
errors-name-to-untap = アンタップするタップ状態のパーマネントをちょうど{ $count }つ指定してください
errors-cant-untap-for-this = { $object }はこのためにアンタップできません
errors-exiled-requirement = 追放したカードはコストの条件を満たしていません
errors-exert-permanent = 消耗できるのはパーマネントだけです
errors-sacrifice-at-least = 少なくとも{ $min }つを生け贄に捧げてください
errors-discarded-requirement = 捨てたカードはコストの条件を満たしていません
errors-revealed-requirement = 公開したカードはコストの条件を満たしていません
errors-tapped-requirement = タップしたパーマネントはコストの条件を満たしていません
errors-reveal-count = 公開する異なるカードを{ $count }枚指定してください
errors-discard-count = 捨てる異なるカードを{ $count }枚指定してください
errors-sacrificed-requirement = 生け贄に捧げたパーマネントはコストの条件を満たしていません
errors-choose-cost-object = コストが求めるオブジェクトを1つ選んでください
errors-behold-count = 条件に合う異なるオブジェクトを{ $count }つ誇示してください
errors-cant-behold = { $object }はこのために誇示できません
errors-exile-or-pay = ちょうど{ $count }つを追放するか、マナを支払ってください
# $counters: counters in words ("two +1/+1 counters").
errors-need-counters = { $counters }が必要です
errors-one-remove-counters-cost = 「カウンターを取り除く」コストは一度に1つしか支払えません
errors-cost-no-counters = そのコストはカウンターを取り除くことを求めていません
errors-cost-no-sacrifice = そのコストは生け贄を求めていません
errors-cost-no-discard = そのコストはカードを捨てることを求めていません
errors-cost-no-exile = そのコストは追放を求めていません
errors-cost-no-blight = そのコストは荒廃を求めていません
errors-cost-no-choice = そのコストはオブジェクトを選ぶことを求めていません
errors-cost-no-tap = そのコストはパーマネントをタップすることを求めていません
errors-cost-no-untap = そのコストはパーマネントをアンタップすることを求めていません
errors-name-counters = 取り除くカウンターをちょうど{ $count }個指定してください
errors-lacks-counters = { $card }には取り除くそれらのカウンターがありません
errors-counters-from-one-object = 取り除くカウンターはすべて同じオブジェクトに置かれているものでなければなりません
errors-cant-lose-counters = { $card }からそれらのカウンターを取り除くことはできません
errors-choose-permanent-type = 唱えるときのパーマネント・タイプを選んでください
errors-permanent-type-used = 今この方法でそのパーマネント・タイプとして唱えることはできません
errors-cant-have-counters-cost = { $card }にはそれらのカウンターを置けません
# $count: how many mana the ability makes.
errors-mana-combination = { $card }には、生み出す{ $count }点のマナの色の指定が必要です
errors-mana-different-colors = { $card }の{ $count }点のマナはそれぞれ異なる色でなければなりません
# $kinds: mana types in words, as an "or" list.
errors-mana-choice = { $card }には{ $kinds }マナの選択が必要です
errors-triggered-mana-choice = 誘発型マナ能力のために{ $kinds }マナを選んでください
# $index: the ability's index on the object.
errors-not-mana-ability = { $card }の能力{ $index }はマナ能力ではありません
errors-mana-ability-not-now = { $card }のマナ能力は今は起動できません
errors-ability-prohibited = { $card }の能力は起動できません
errors-ability-once-per-turn = このターン、{ $card }の能力{ $index }はすでに起動されています
errors-ability-once-ever = { $card }の能力はすでに起動されています
errors-no-alternative-spell-cost = 現在、この呪文のマナ・コストを別の方法で支払えるようにするものはありません
errors-one-cost-with-options = 選択肢のあるコストは、1つの呪文や能力につき1つまでしか扱えません
errors-name-one-option = 選択肢のあるコストの選択肢を1つだけ指定してください
errors-choose-cost-option = コストの{ $count }つの選択肢のうち、どれを支払うか選んでください
errors-no-alternative-cost = { $card }には代替コストがありません
errors-alternative-condition = 代替コストの条件が満たされていません
errors-no-flash-surcharge = { $card }には瞬速のための追加コストがありません
errors-no-own-flash = { $card }には、瞬速を持っているかのように唱えられるようにする自身の能力がありません
errors-life-cost-once = { $card }のライフ・コストは1回だけ支払えます
errors-no-life-payment = { $card }はこの呪文のためのライフの支払いを提示していません
errors-no-mana-for-counters = { $card }はこの呪文のためのカウンター用のマナの支払いを提示していないか、二度指定されています
# $cost: a mana cost in symbols.
errors-phyrexian-count = コスト{ $cost }には、指定どおりライフで支払えるマナ・シンボルが{ $count }個しかありません
errors-no-such-special-action = そのような特別な処理はありません
errors-special-action-only-mana = この特別な処理に必要なのはマナだけです
errors-no-free-cast = これをマナ・コストを支払うことなく唱えられるようにするものはありません
errors-cast-max-mana-value = この方法で唱える呪文はマナ総量が{ $max }以下でなければなりません
errors-cant-cast-this-way = { $card }はこの方法で唱えられません
# $source: the object whose ability or effect the player named as what lets
# them play $card.
errors-not-permitted-by = { $source }では{ $card }をこの方法でプレイできません
errors-played-by-resolving-effect = このカードは{ $source }ではなく、解決中の効果によってプレイします
# $way: errors-by-*.
errors-cast-this-way-by = この方法で唱える呪文は{ $way }ことで唱えます
errors-nothing-lets-cast-by = これを{ $way }ことで唱えられるようにするものはありません
errors-by-life-equal-mana-value = そのマナ総量に等しい点数のライフを支払う
errors-by-waterbending-mana-value = 水操り{"{"}X{"}"}（Xはそのマナ総量）を行う
errors-isnt-creature-type = { $name }はクリーチャー・タイプではありません
errors-choose-one-creature-type = クリーチャー・タイプを1つ選んでください
errors-cost-no-creature-type = そのコストはクリーチャー・タイプを求めていません
errors-unknown-card = 不明なカードは唱えられません
errors-cant-be-cast = { $card }は唱えられません
errors-legendary-sorcery = 伝説のソーサリーやインスタントには伝説のクリーチャーかプレインズウォーカーが必要です
# $source: what says it can't be cast.
errors-cant-be-cast-because = { $card }は唱えられません（{ $source }）
errors-cant-be-cast-now = { $card }は今は唱えられません
errors-one-mode-or-several = モードを1つか複数のどちらかで指定してください
errors-no-optional-cost = { $card }には任意の追加コストがありません
errors-cost-no-return = そのコストはパーマネントを戻すことを求めていません
errors-ability-not-modal = この能力はモードを持っていません
errors-choose-ability-mode = { $card }の能力の{ $count }つのモードから1つを選んでください
errors-mode-already-chosen = そのモードはすでに選ばれています
errors-ability-not-now = { $card }の能力は今は起動できません
errors-ability-cost-extras = 能力のコストには、キッカー、瞬速のための追加コスト、召集、即席、探査、犠牲、チームワーク、取り除くカウンターはありません
errors-ability-no-alternative-cost = この能力には代替コストがありません
