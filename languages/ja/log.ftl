# ゲーム・ログ：起きたこと1つにつき1メッセージ（GameState::log、
# engine/log.rs）。
#
# Values, unless a message says otherwise: $player is a player's name;
# $card (and $source, $target, $from, $to and other names of objects) is
# a card's or token's name, or the words for a face-down object
# (log-face-down-*), or an object's id ("#12") when nothing else is
# known; $count, $amount and $n are numbers; $cost and $mana are mana
# symbols ("{2}{U}"); $zone a zone (zone-*); $step a step (step-*);
# $counters counters in words (counters).

## Names.

# What a face-down object is called (rule 708.2).
log-face-down-spell = 裏向きの呪文
log-face-down-creature = 裏向きのクリーチャー
log-face-down-land = 裏向きの土地
log-face-down-card = 裏向きのカード
log-hidden-card = カード
# An ability on the stack, by its source.
log-ability-of = { $source }の能力

## The game.

log-first-turn = { $player }が先攻になった
log-game-begins = ゲームが始まった
log-game-restarts = ゲームが再開始された
log-mulligans = { $player }はマリガンした
log-keeps = { $player }は手札をキープした
log-reveals-from-opening-hand = { $player }は初期手札から{ $card }を公開した
log-begins-with-on-battlefield = { $player }は{ $card }が戦場に出ている状態でゲームを開始した
log-concedes = { $player }は投了した
log-loses-game = { $player }はゲームに敗北した
log-wins-game = { $player }はゲームに勝利した
log-effect-draw = 効果によりゲームは引き分けになった
log-effect-wins = 効果により{ $player }がゲームに勝利した
log-game-draw = ゲームは引き分けになった

## Mechanics (keyword abilities and actions).

log-adventure = { $card }は出来事に出た
log-airbent = { $card }は風操りされた
log-exiled-to-collect-evidence = 証拠収集のために{ $card }が追放された
log-collects-evidence = { $player }は証拠を収集した
# $devoured: the creature sacrificed to $card.
log-devours = { $card }は{ $devoured }を貪食した
log-sacrificed-as-it-enters = { $card }が戦場に出るに際し{ $sacrificed }が生け贄に捧げられた
log-doesnt-enter = { $card }は戦場に出ない
log-transformed-since = { $card }はその後すでに変身しているため、再び変身しなかった
log-not-double-faced-transform = { $card }は両面でないため、変身しなかった
# $from and $to: the face's names before and after.
log-transforms = { $from }は{ $to }に変身した
log-flips = { $from }は反転して{ $to }になった
log-enters-flipped = { $card }は反転した状態（{ $to }）で戦場に出た
log-becomes-day = 昼になった
log-becomes-night = 夜になった
log-not-double-faced-stays = { $card }は両面でないため、元の場所にとどまった
# $enlisted: the creature tapped for $card.
log-enlists = { $card }は{ $enlisted }を徴募した
log-exerted = { $card }は消耗した
# $kind: how the card is turned face down.
log-face-down-onto-battlefield = { $player }はカードを裏向きで戦場に出した（{ $kind ->
    [morph] 変異
    [disguise] 変装
    [manifest] 予示
    [cloak] 偽装
   *[stated] 指定された特性で
    }）
# $what: what the object was called face down; $card: its name.
log-revealed-as = { $what }が公開された：{ $card }
log-revealed-stays-face-down = { $what }が公開され、裏向きのままになった：{ $card }
log-turns-face-up = { $player }は裏向きのパーマネントを表向きにした：{ $card }
log-turns-face-down = { $card }は裏向きになった
log-to-hand-instead = { $card }は代わりにオーナーの手札に加えられた
# $mana: a type of mana (color-*).
log-unspent-mana-becomes = { $player }の使われなかったマナは、失われる代わりに{ $mana }になった
log-exiled-to-forage = 食料集めのために{ $card }が追放された
log-forages = { $player }は食料集めをした
log-foretells = { $player }はカードを予顕した
# $spell: the inset spell's name; $kind: its subtype ("Adventure",
# "Omen"); $card: the card's own name.
log-cast-as-inset = { $spell }が{ $kind }として唱えられた（{ $card }）
log-madness-exile = { $card }は追放領域に捨てられた（マッドネス{ $cost }）
log-exiled = { $card }は追放された
# $first, $second: the two cards.
log-cant-meld = { $first }と{ $second }は合体できないため、追放されたままになった
log-miracle-declined = { $player }は{ $card }を公開しなかった
log-miracle-reveal = { $player }は{ $card }を引くときに公開した（奇跡{ $cost }）
log-returned-to-hand-as-cost = { $card }はコストとしてオーナーの手札に戻された
log-shuffled-into-library = { $card }はオーナーのライブラリーに加えて切り直された
log-phases-out = { $card }はフェイズ・アウトした
log-phases-in = { $card }はフェイズ・インした
log-plots = { $player }は{ $card }を計画した
log-suspends = { $player }は時間カウンターを{ $count }個置いて{ $card }を待機した
log-becomes-plotted = { $card }は計画済みになった
log-becomes-foretold = { $card }は予顕された
log-becomes-prepared = { $card }は準備済みになった
log-becomes-unprepared = { $card }は準備済みでなくなった
log-cast-prototyped = { $card }は試作で唱えられた
log-exiled-rebound = { $card }は追放された（反復）
log-encoded = { $card }は{ $creature }に暗号化されて追放された
log-exiled-haunting = { $card }は{ $creature }に取り憑いて追放された
log-riot-counter = { $card }は+1/+1カウンター1個が置かれた状態で戦場に出る（暴動）
log-tribute-paid = { $player }は貢納した：{ $card }は+1/+1カウンター{ $count }個が置かれた状態で戦場に出る
log-tribute-not-paid = { $card }の貢納は支払われなかった
log-enters-with-chosen-counter = { $card }は{ $counters }が置かれた状態で戦場に出る
log-riot-haste = { $card }は速攻を得た（暴動）
log-unleash-counter = { $card }は+1/+1カウンター1個が置かれた状態で戦場に出る（解鎖）
# $half: the name of the half cast.
log-cast-as-half = { $card }は{ $half }として唱えられた
# A Room's door (rule 709.5): $unlocks is "unlocks" or "locks", $door
# "left" or "right".
log-door = { $player }は{ $card }の{ $door ->
    [left] 左
   *[right] 右
    }のドアを{ $unlocks ->
    [unlocks] 開放した
   *[locks] 施錠した
}
log-ring-tempts = 指輪が{ $player }を誘惑した
log-ring-bearer = { $card }は{ $player }の指輪所持者になった
log-votes = { $player }は{ $choice }に投票した
log-votes-secretly = { $player }は秘密裏に投票した
log-speed = { $player }のスピードは{ $speed }になった
log-enduring-story = { $player }は不朽の物語を持つようになった
log-citys-blessing = { $player }は都市の承認を得た
log-becomes-monarch = { $player }は統治者になった
log-takes-initiative = { $player }はイニシアチブを得た
log-exiled-warp = { $card }は追放された（ワープ）
log-waterbends = { $player }は水を操った

## Turns and steps.

# $turn: the turn's number.
log-turn-step = ターン{ $turn }（{ $player }）：{ $step }
log-skips-turn = { $player }は自分のターンを飛ばした
log-skips-combat = { $player }は戦闘フェイズを飛ばした
log-skips-step = { $player }は{ $step }を飛ばした
log-first-turn-draw-skipped = 最初のターン：ドローを飛ばした
log-additional-step = このステップの後に追加の{ $step }が続くことになった
log-additional-steps = このフェイズの後に追加の{ $step }が{ $count }回続くことになった
log-extra-turn = { $player }は追加のターンを得た
log-extra-turn-after-next = { $player }は次の自分のターンの後に追加のターンを得る

## Casting, playing and abilities.

# $id: the spell's object id ("#12").
log-casts = { $player }は{ $card }を唱えた（{ $id }）
log-casts-kicked = { $player }は{ $card }をキッカーして唱えた（{ $id }）
log-plays = { $player }は{ $card }をプレイした
# $index: which of the source's abilities.
log-activates = { $player }は{ $source }の能力{ $index }を起動した
log-chooses-mode = { $player }はモード{ $mode }を選んだ
# $source: what lets the player pay (a special action's source).
log-pays-for = { $player }は{ $cost }を支払った（{ $source }）
log-mana-rider-triggers = { $card }のマナが使われたため、その能力が誘発した
# $pool: the mana in the pool, as symbols.
log-adds-mana = { $player }はマナを加えた。マナ・プールは{ $pool }になった
log-not-cast = { $card }は唱えられなかった
log-not-played = { $card }はプレイされなかった
log-copy-not-cast = { $card }のコピーは唱えられなかった
log-exiled-leaving-stack = { $card }は墓地に置かれる代わりに追放された

## Costs.

log-exiled-as-cost = { $card }はコストとして追放された
log-sacrificed-as-cost = { $card }はコストとして生け贄に捧げられた
log-pays-life = { $player }は{ $amount }点のライフを支払った
log-doesnt-pay = { $player }は支払わなかった
log-blights = { $player }は荒廃{ $count }を行った（{ $card }）
log-beholds = { $player }は{ $card }を誇示した
log-beholds-for = { $player }は{ $card }のために誇示した
log-reveals-from-hand-for = { $player }は{ $card }のために手札からカードを1枚公開した
# $card: a card, or a creature type revealed.
log-reveals = { $player }は{ $card }を公開した
log-splices = { $player }は{ $spell }に{ $card }を連繋した
log-reveals-hand = { $player }は手札を公開した
log-arranges-graveyard = { $player }は自分の墓地を並べ替えた
log-arranges-graveyard-at-random = { $player }は自分の墓地を無作為に並べ替えた
log-reveals-for = { $player }は{ $card }を公開した（{ $source }）
log-reveals-from-graveyard = { $player }は自分の墓地から{ $card }を公開した
log-reveals-from-outside = { $player }はゲームの外部から{ $card }を公開した
log-puts-into-hand-from-outside = { $player }はゲームの外部から{ $card }を自分の手札に加えた
log-puts-companion-into-hand = { $player }は相棒の{ $card }を手札に加えた
log-puts-on-top-from-outside = { $player }はゲームの外部から{ $card }を自分のライブラリーの一番上に置いた
log-puts-into-library-from-outside = { $player }はゲームの外部から{ $card }を自分のライブラリーに加えた

## Triggered abilities and the stack.

# $text: the ability's rules text.
log-triggers-text = { $card }が誘発した：{ $text }
log-triggers = { $card }が誘発した
log-triggers-additional = { $card }がさらにもう1回誘発した
log-delayed-triggers = { $source }の遅延誘発型能力が誘発した
log-delayed-mana-ability-triggers = { $source }の遅延誘発型能力が誘発した（マナ能力）
# $ability: the name of a player's inherent ability ("Speed").
log-player-ability-triggers = { $player }の{ $ability }の能力が誘発した
log-reflexive-triggers = { $source }の再帰誘発型能力が誘発した
log-mana-ability-triggers = { $card }が誘発した（マナ能力）
log-ability-removed-no-modes-chosen = { $source }の能力は取り除かれた：モードが選ばれなかった
log-ability-removed-no-mode-chosen = { $source }の能力は取り除かれた：モードが選ばれなかった
log-ability-removed-no-modes-left = { $source }の能力は取り除かれた：選べるモードが残っていなかった
log-ability-removed-no-targets = { $source }の能力は取り除かれた：適正な対象がなかった
log-ability-on-stack = { $source }の能力がスタックに置かれた
log-resolves = { $card }が解決された
log-ability-resolves = { $source }の能力が解決された
# $card: a spell, or an ability (log-ability-of).
log-fizzles = { $card }は解決されなかった：すべての対象が不適正だった
log-countered = { $card }は打ち消された
log-x-becomes = { $item }のXの値が{ $value }になる
log-cant-be-countered = { $card }は打ち消されなかった
log-retargeted = { $card }の対象が変更された
log-targets-cant-change = { $card }の対象は変更できなかった
log-target-cant-change = { $card }の対象は変更できなかった
# $index: which target, from 0.
log-target-becomes = { $card }の対象{ $index }は{ $to }になった
log-copies = { $player }は{ $card }をコピーした
log-put-on-stack-as-copy = { $player }は{ $card }をスタックに戻した
log-not-copied = { $card }はコピーされなかった

## Combat.

# $action: "attack" or "block".
log-pays-to = { $player }は{ $action ->
    [attack] 攻撃する
   *[block] ブロックする
    }ために{ $mana }を支払った
log-pays-cost-to = { $player }は{ $action ->
    [attack] 攻撃する
   *[block] ブロックする
    }ためのコストを支払った
log-attacks-with-nothing = { $player }は何も攻撃に参加させなかった
# $attackers: a list of names.
log-attacks-with = { $player }は{ $attackers }で攻撃した
log-attack-as-band = { $creatures }がバンドを組んで攻撃する
log-no-blockers = { $player }はブロック・クリーチャーを指定しなかった
log-refuses-cost-to-block = { $player }はブロックのためのコストの支払いを拒否した
log-refuses-cost-to-attack = { $player }は攻撃のためのコストの支払いを拒否した
# $blocks: a list of log-blocker.
log-blocks = { $player }：{ $blocks }
log-blocker = { $blocker }が{ $attacker }をブロックした
log-stops-being-creature-in-combat = { $card }は戦闘中にクリーチャーでなくなった
# $assignment: a list of log-assignment.
log-assigns = { $card }は{ $assignment }を割り振った
log-assignment = { $target }に{ $amount }点
log-shield-division = { $player }は盾を{ $parts }に適用させた
log-shield-division-recipient-part = { $recipient }へのダメージ{ $amount }点
log-shield-division-part = { $source }のダメージ{ $amount }点
log-optional-prevention = { $player }は{ $card }で、{ $source }が{ $recipient }に与えようとしているダメージのうち{ $amount }点を軽減させた
log-optional-prevention-declined = { $player }は{ $card }で、{ $source }が{ $recipient }に与えようとしているダメージを軽減させなかった
log-prevention-division = { $player }は{ $card }で{ $parts }を軽減させた
log-enters-attacking = { $card }は攻撃している状態で戦場に出た
log-is-attacking = { $card }は攻撃している
log-is-blocking = { $blocker }は{ $attacker }をブロックしている
log-removed-from-combat = { $card }は戦闘から取り除かれた
log-becomes-unblocked = { $card }はブロックされていない状態になった
log-effect-blocks = { $blocker }は{ $attacker }をブロックした
log-blocks-band-mate = { $blocker }は同じバンドの{ $attacker }もブロックする

## Damage and life.

log-lifelink = 絆魂：{ $card }
# $target: a player or an object.
log-deals-damage = { $source }は{ $target }に{ $amount }点のダメージを与えた
log-damage-redirected = { $target }へのダメージは代わりに{ $to }に与えられた
log-some-damage-redirected = { $source }から{ $target }への{ $amount }点のダメージは代わりに{ $to }に与えられた
log-damage-cant-be-prevented = { $source }から{ $target }へのダメージは軽減できなかった
log-damage-prevented = { $source }から{ $target }へのダメージは軽減された
log-some-damage-prevented = { $source }から{ $target }への{ $amount }点のダメージは軽減された
# $n: the damage added; $amount: the damage now.
log-damage-plus = { $source }は代わりにその点数に{ $n }を足した点数のダメージを与えた（{ $amount }）
log-damage-replaced = { $source }は{ $target }に{ $amount }点のダメージを与える代わりに別のことが起きた
log-damage-double = { $source }は代わりにその2倍のダメージを与えた（{ $amount }）
log-damage-triple = { $source }は代わりにその3倍のダメージを与えた（{ $amount }）
log-damage-instead = { $source }は代わりに{ $amount }点のダメージを与えた
# $counters: how many of which kind ("2 poison counters").
log-player-counters = { $player }は{ $counters }を得た
# $life: the life total after.
log-gains-life = { $player }は{ $amount }点のライフを得た（{ $life }）
log-loses-life = { $player }は{ $amount }点のライフを失った（{ $life }）
log-life-gain-replaced = { $player }の{ $amount }点のライフ獲得は置換された
log-life-payment-replaced = { $player }の{ $amount }点のライフの支払いは置換された
log-loss-replaced = { $player }のゲームの敗北は置換された
log-life-loss-replaced = { $player }の{ $amount }点のライフの喪失は置換された
log-life-total-becomes = { $player }のライフ総量は{ $life }になった
# $life: the player's life total; $value: the creature's power or
# toughness.
log-exchanges-life = { $player }はライフ総量{ $life }と{ $card }の{ $value }を交換した
log-damage-removed = { $card }に与えられていたダメージが取り除かれた

## Zones.

# $from, $to: zones; $id, $new_id: the object's ids before and after
# (rule 400.7).
log-moves = { $card }は{ $from }から{ $to }に移動した（{ $id }は{ $new_id }になった）
log-moves-hidden = カード1枚が{ $from }から{ $to }に移動した
log-moves-too = { $card }は{ $from }から{ $to }に移動した（{ $id }も{ $new_id }になった）
log-draws = { $player }はカードを1枚引いた
log-learns = { $player }は履修を行った
log-draws-from-empty-library = { $player }は空のライブラリーからカードを引こうとした
log-cant-draw-more = { $player }はこのターン、2枚以上のカードを引けなかった
log-draw-replaced = { $player }のドローは置換された
log-draws-replaced = { $player }のカード{ $count }枚を引く指示は置換された
log-scry-replaced = { $player }の占術{ $count }は置換された
log-discards = { $player }は{ $card }を捨てた
log-discards-onto-library = { $player }はカードを1枚捨て、それを自分のライブラリーの一番上に置いた
log-shuffles = { $player }はライブラリーを切り直した
log-mills = { $player }は{ $count }枚切削した
log-fateseals = { $player }は{ $owner }のライブラリーを運命封印した
log-scries = { $player }は占術を行った
log-surveils = { $player }は諜報を行った
log-looks-at = { $player }はカード{ $count }枚を見た
log-revealed = { $card }が公開された
log-revealed-top-new-object = 公開された一番上のカードは新しいオブジェクトになった（{ $id }）
log-chosen-at-random = { $card }が無作為に選ばれた
log-exiled-face-down = カード{ $count }枚が裏向きで追放された
log-face-down-pile-shuffled = 裏向きのカード{ $count }枚の束が切り混ぜられた
log-separates-piles = { $player }はカードを{ $first }枚と{ $second }枚の束に分けた
log-chooses-pile = { $player }は束を1つ選んだ
log-separates-into-piles = { $player }はカードを{ $count }つの束に分けた
log-pile-chosen-at-random = { $player }の束のうち1つが無作為に選ばれた
log-exiled-instead = { $card }は代わりに追放された
log-shuffled-instead = { $card }は代わりにオーナーのライブラリーに加えて切り直された
log-top-of-library-instead = { $card }は代わりにオーナーのライブラリーの一番上に置かれた
log-goes-on-top-instead = { $card }は代わりにオーナーのライブラリーの一番上に置かれた
log-bottom-of-library-instead = { $card }は代わりにオーナーのライブラリーの一番下に置かれた
log-onto-battlefield-instead = { $card }は代わりに戦場に出た
log-discard-replaced = { $card }は捨てられ、墓地に置かれる代わりに置換効果が適用された
log-copy-ceases-to-exist = { $card }のコピーは消滅した
log-token-left-stays = { $card }は戦場を離れたトークンであるため、その場にとどまった
log-revealed-instead = { $card }が公開された
log-optional-replacement-applied = { $player }は{ $card }に置換効果を適用することを選んだ
log-optional-replacement-declined = { $player }は{ $card }に置換効果を適用しないことを選んだ
log-orders-library-cards = { $player }はライブラリーに置かれるカードの順番を決めた
log-orders-graveyard-cards = { $player }は墓地に置かれるカードの順番を決めた

## Permanents.

log-cant-enter = { $card }は戦場に出られなかった
log-cant-enter-stays = { $card }は戦場に出られず、元の場所にとどまった
log-cant-enchant-stays = { $card }はそれをエンチャントできず、元の場所にとどまった
log-nothing-to-enchant-stays = { $card }はエンチャントできるものがなく、元の場所にとどまった
log-enters-unattached = { $card }は何にもつけられていない状態で戦場に出た
log-enters-attached = { $card }は{ $to }につけられた状態で戦場に出た
log-attached-to = { $card }は{ $to }につけられた
log-becomes-unattached = { $card }ははずれた
log-paired = { $card }は{ $with }と組になった
log-unpaired = { $card }と{ $with }は組でなくなった
log-enters-tapped = { $card }はタップ状態で戦場に出た
log-nothing-to-behold-tapped = { $card }は誇示するものがなく、タップ状態で戦場に出た
log-nothing-to-reveal-tapped = { $card }は公開するカードがないので、タップ状態で戦場に出た
log-no-name-can-be-chosen = { $card }のために選べるカード名がなかった
# $copied: what it copies.
log-enters-as-copy = { $card }は{ $copied }のコピーとして戦場に出た
log-becomes-copy = { $card }は{ $copied }のコピーになった
# $chosen: the object chosen.
log-permanent-chooses = { $card }は{ $chosen }を選んだ
log-exiles-as-it-enters = { $card }は戦場に出るに際し{ $exiled }を追放した
log-protects = { $player }は{ $card }を守ることになった
log-now-protects = { $player }が今後{ $card }を守ることになった
# $chosen: the player chosen.
log-chooses-friend = { $player }は{ $chosen }を友として選んだ
log-chooses-foe = { $player }は{ $chosen }を敵として選んだ
log-chooses-player-for = { $player }は{ $card }のために{ $chosen }を選んだ
log-chooses-number-for = { $player }は{ $card }のために{ $number }を選んだ
log-chooses-direction-for = { $player }は{ $card }のために{ $direction ->
    [left] 左
   *[right] 右
    }を選んだ
log-chooses-parity-for = { $player }は{ $card }のために{ $parity ->
    [even] 偶数
   *[odd] 奇数
    }を選んだ
# $word: one of the two words the card offers ("war", "peace").
log-chooses-word-for = { $player }は{ $card }のために{ $word }を選んだ
# $option: which of the permanent's options it becomes.
log-becomes-option = { $card }は選択肢{ $option }になった
# $what: what kind of thing was chosen.
log-chooses-for = { $player }は{ $card }のために{ $what ->
    [creature-type] クリーチャー・タイプ
    [card-type] カード・タイプ
    [basic-land-type] 基本土地タイプ
    [land-type] 土地タイプ
    [planeswalker-type] プレインズウォーカー・タイプ
    [color] 色
    [card-name] カード名
    [nonland-card-name] 土地でないカードの名前
    [land-card-name] 土地・カードの名前
    [creature-card-name] クリーチャー・カードの名前
    [artifact-card-name] アーティファクト・カードの名前
    [nonbasic-land-card-name] 基本でない土地・カードの名前
    [not-basic-land-card-name] 基本土地・カード以外のカード名
    [nonartifact-nonland-card-name] アーティファクトでも土地でもないカードの名前
    [noncreature-nonland-card-name] クリーチャーでも土地でもないカードの名前
   *[mode] モード
    }を1つ選んだ
log-enters-under-control = { $card }は代わりに{ $player }のコントロール下で戦場に出た
log-exiled-instead-of-entering = { $card }は戦場に出る代わりに追放された
log-token-nothing-to-enchant = { $card }はエンチャントできるものがないため、そのトークンは生成されなかった
# $token: the token's name; $id: its object id.
log-creates-token = { $player }は{ $token }・トークンを生成した（{ $id }）
log-gets-emblem = { $player }は紋章を得た（{ $id }）
log-indestructible-survives = { $card }は破壊不能であるため、生き残った
log-destroyed = { $card }は破壊された
log-shield-counter-removed = { $card }は破壊されなかった：代わりに盾カウンターが1個取り除かれた
log-not-destroyed-effect-instead = { $card }は破壊されなかった：代わりに{ $source }の効果が起きた
log-not-countered-effect-instead = { $card }は打ち消されなかった：代わりに{ $source }の効果が起きた
log-regenerates = { $card }は再生した
log-cant-be-exiled = { $card }は追放されなかった
log-cant-be-sacrificed = { $card }は生け贄に捧げられなかった
log-sacrifices = { $player }は{ $card }を生け贄に捧げた
log-sacrificed-sba = { $card }は生け贄に捧げられた（状況起因処理）
log-put-into-graveyard = { $card }はオーナーの墓地に置かれた
log-put-into-graveyard-unattached = { $card }はオーナーの墓地に置かれた（適正につけられていなかった）
log-legend-rule = レジェンド・ルール：{ $card }は墓地に置かれた
log-turned-face-up = { $card }は表向きになった
log-cant-have-counters = { $card }にはカウンターを置けなかった
log-gets-counters = { $card }に{ $counters }が置かれた
log-counters-moved = { $counters }が{ $from }から{ $to }に移動した
log-counters-removed = { $card }から{ $counters }が取り除かれた
# $change: the change to power and toughness ("+2/+2").
log-pump = { $card }はターン終了時まで{ $change }の修整を受けた
log-gains-control = { $player }は{ $card }のコントロールを得た
log-becomes-level = { $card }はレベル{ $level }になった
log-becomes-suspected = { $card }は容疑をかけられた
log-no-longer-goaded = { $card }はけしかけられていない状態になった
log-no-longer-suspected = { $card }は容疑をかけられていない状態になった
log-becomes-harnessed = { $card }は制御された
log-becomes-renowned = { $card }は高名になった
log-ceases-to-be-bestowed = { $card }は授与されていない状態になった
log-ceases-to-be-mutating = { $card }は変容しない状態になった
log-mutates-over = { $player }は{ $card }を{ $creature }の上に変容させた
log-mutates-under = { $player }は{ $card }を{ $creature }の下に変容させた
log-becomes-monstrous = { $card }は怪物的になった
log-becomes-solved = { $card }は解決済みになった
log-becomes-saddled = { $card }は騎乗された
log-explores = { $card }は探検した：{ $revealed }が公開された
log-clash-reveals = { $player }は激突のために{ $card }（マナ総量{ $mana_value }）を公開した
log-clash-bottom = { $player }は{ $card }を自分のライブラリーの一番下に置いた
log-clash-won = { $player }が激突に勝った
log-clash-no-winner = 誰も激突に勝たなかった

## Choices.

# $choice: what was chosen (a type, a name, a number, a color, colors).
log-chooses = { $player }は{ $choice }を選んだ
log-number-chosen-at-random = 無作為に{ $choice }が選ばれた
log-secretly-chooses-creature-type = { $player }はクリーチャー・タイプを1つ秘密裏に選んだ
log-secretly-chooses-player = { $player }は対戦相手1人を秘密裏に選んだ
log-reveals-chosen-player = { $player }は選んだプレイヤーを公開した：{ $chosen }
log-secretly-chooses-number = { $player }は数を1つ秘密裏に選んだ
log-reveals-number = { $player }は選んだ数{ $number }を公開した
log-guesses-number = { $player }は数を{ $number }と推測した
# $life: how much life the bid is.
log-bids-life = { $player }はライフを{ $life }点入札した
log-lets-bid-stand = { $player }は{ $life }点の入札を受け入れた
# $from, $to: the words a text-changing effect replaces.
log-text-changed = 文章が変更された：{ $from }は{ $to }になった
log-exchanges-text-boxes = { $first }と{ $second }の文章欄が交換された
log-applies-replacement = { $player }は{ $source }の置換効果を適用した
log-declines-replacement = { $player }は{ $source }の置換効果を適用しなかった
log-gives-gift = { $player }は贈呈した
log-assists = { $player }は{ $card }のために{ $mana }を支払った
log-exiles-opening-hand = { $player }は{ $card }により手札をすべて追放し、同じ枚数のカードを引いた
log-coins-flipped-to-keep-one = { $player }はコイン{ $count }枚を投げ、1枚だけ残す：表が{ $heads }回
log-coins-were-for = それらのコインは{ $object }のもの
log-coins-flipped = コイン{ $count }枚を投げた：表が{ $heads }回
log-die-rolled = { $player }は{ $sides }面ダイスで{ $natural }を出した（結果{ $result }）
log-die-roll-ignored = { $player }は{ $natural }の出目を無視した
log-die-result-changed = { $player }は結果{ $from }を{ $to }にした（{ $card }）
log-die-result-exchanged = { $player }は結果{ $from }を{ $to }と交換した（{ $card }）
log-assigned-to-sector = { $card }は{ $sector ->
        [alpha] α
        [beta] β
       *[gamma] γ
    }区画に入った
log-ventures-into-room = { $player }は{ $room }（{ $card }）に進んだ
log-completes-dungeon = { $player }は{ $card }を踏破した
log-cant-venture = { $player }はこのターンにもうダンジョンを探索できない
log-flips-heads = { $player }のコインは表が出た
log-flips-tails = { $player }のコインは裏が出た
log-wins-flip = { $player }はコイン投げに勝った
# $count: the coins flipped; $won: how many of the flips the player won.
log-wins-flips = { $player }はコイン投げ{ $count }回のうち{ $won }回に勝った
log-loses-flip = { $player }はコイン投げに負けた

## Replacement effects (rule 616.1): the order the engine applied them
## in, and what GameState::replacement_choices shows.

# $effect: the effect applied first (replacement-label-*, or its source,
# log-effect-source); $others: a list of the others.
log-replacement-first-chosen = { $player }は{ $effect }の効果を最初に適用した（選択による。他に適用可能なもの：{ $others }）
log-replacement-first-default = { $player }は{ $effect }の効果を最初に適用した（既定：タイムスタンプが最も早いもの。他に適用可能なもの：{ $others }）
# A replacement effect of a permanent's ability, named by the permanent.
log-effect-source = { $card }
replacement-label-redirection-effect = 移し替え効果
replacement-label-doubling-effect = ダメージを2倍にする効果
replacement-label-prevention-shield = 軽減の盾
replacement-label-regeneration-shield = 再生の盾
replacement-label-shield-counter = { $card }の盾カウンター
replacement-label-stun-counter = { $card }の麻痺カウンター
replacement-label-protection = { $card }のプロテクション
replacement-label-loyalty = { $card }の忠誠度
# $counter: a kind of counter (counter-*).
replacement-label-intrinsic-counters = { $card }の{ $counter }カウンター
replacement-label-played-enters-tapped = 「この方法でプレイされた各土地はタップ状態で戦場に出る」
replacement-label-finality-counter = 終了カウンター
replacement-label-enters-under-control = 「代わりに{ $player }のコントロール下で戦場に出る」

# The event replacement effects would modify, as a choice of their order
# shows it.
replacement-event-damage = { $source }から{ $target }への{ $amount }点のダメージ
replacement-event-gain-life = { $player }が{ $amount }点のライフを得る
replacement-event-pay-life = { $player }が{ $amount }点のライフを支払う
replacement-event-lose-game = { $player }がゲームに敗北する
replacement-event-lose-life = { $player }が{ $amount }点のライフを失う
replacement-event-put-into-graveyard = { $card }が墓地に置かれる
replacement-event-enters = { $card }が戦場に出る
replacement-event-would-enter = { $card }が戦場に出る
replacement-event-destroyed = { $card }が破壊される
replacement-event-untap = { $card }がアンタップする
replacement-event-countered = { $card }が打ち消される
replacement-event-draw = { $player }がカードを1枚引く
replacement-event-draws = { $player }がカードを{ $count }枚引く
replacement-event-learn = { $player }が履修を行う
# $counter: a kind of counter (counter-*); $target: a player or object.
replacement-event-counters = { $target }に{ $counter }カウンターが{ $count }個置かれる
# $tokens: a list of replacement-token-count.
replacement-event-tokens = { $player }が{ $tokens }を生成する
replacement-token-count = { $token }・トークン{ $count }つ
replacement-event-tapped-for-mana = { $card }がマナを引き出す目的でタップされる
replacement-event-adds-mana = { $card }がマナを加える
replacement-event-mill = { $player }が{ $count }枚切削する
replacement-event-proliferate = { $player }が{ $count }回増殖を行う
replacement-event-copy-spell = { $player }が{ $card }を{ $count }回コピーする
replacement-event-scry = { $player }が占術{ $count }を行う
replacement-event-villainous-choice = { $player }が{ $count }回、悪逆な選択に直面する
replacement-event-lose-unspent-mana = { $player }が使われなかったマナを失う
# A keyword action a replacement effect modifies: $action is "explores"
# or "connives".
replacement-event-keyword-action = { $card }が{ $action ->
    [explores] 探検する
   *[connives] 謀議を行う
}
