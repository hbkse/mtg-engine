# The board and the stack as a client shows them (queries::board_view,
# card_summary, stack_view): names, keywords, choices made, counters.

# A player named by their name (no reader, or more than two players):
# $name is the name, as the player gave it.
view-player-name = { $name }

## A permanent's designations (each a marker effects can identify).

view-designation-solved = 解決済み
view-designation-suspected = 容疑者
view-designation-sector = { $sector ->
        [alpha] α
        [beta] β
       *[gamma] γ
    }区画
view-designation-renowned = 高名
view-designation-monstrous = 怪物的
view-designation-ring-bearer = 指輪所持者
view-designation-harnessed = 制御済み
view-designation-saddled = 騎乗済み
view-designation-prepared = 準備済み

## Choices made for a permanent (rules 614.12a, 607.2d).

# $kind is the creature type; $secretly is "yes" when it was chosen in
# secret (rule 607.2d).
view-chosen-creature-type = { $secretly ->
    [yes] 選ばれたクリーチャー・タイプ：{ $kind }（秘密裏に選ばれた）
   *[no] 選ばれたクリーチャー・タイプ：{ $kind }
}
# A secret choice the state doesn't show (GameState::view_for hides it).
view-chosen-creature-type-hidden = 秘密裏に選ばれたクリーチャー・タイプ
# $kind is a land type or a planeswalker type.
view-chosen-type = 選ばれたタイプ：{ $kind }
# $color is a color's name ("red").
view-chosen-color = 選ばれた色：{ $color }
# $name is a card name.
view-chosen-name = 選ばれたカード名：{ $name }
# $kind is a card type's name ("creature").
view-chosen-card-type = 選ばれたカード・タイプ：{ $kind }
view-chosen-abilities = 選ばれた能力：{ $abilities }
view-chosen-anchor-word = 選ばれた語：{ $word }
view-circled-colors = 丸で囲まれた色：{ $colors }
# $kinds are the creature types noted for it ("Elf and Druid").
view-noted-creature-types = 記録されたクリーチャー・タイプ：{ $kinds }
view-stored-results = 保存された結果：{ $results }
view-chosen-number = 選ばれた数：{ $number }
view-chosen-direction = 選ばれた方向：{ $direction ->
    [left] 左
   *[right] 右
}
# $player is a player in words ("you", "your opponent", a name).
view-chosen-player = 選ばれたプレイヤー：{ $player }
# $player as above; $word is one of the two the card offers ("war", "peace").
view-chosen-word = { $player }が選んだ言葉：{ $word }
view-chosen-player-hidden = 秘密裏に選ばれたプレイヤー

## Battles and attacks.

# Rules 310.9 / 310.9e: $player is a player in words.
view-protected-by = 守る者：{ $player }
# Rules 506.3 / 508.1b: $name is the attacked permanent's name.
view-attacks = { $name }を攻撃している
view-band = バンド
view-band-number = バンド{ $number }
view-in-a-band = { $creatures }とバンドを組んでいる

## Face-down permanents and spells (rule 708.2a).

# What a face-down permanent is: $power and $toughness are numbers,
# $artifact is "yes" for an artifact creature, $how is how it came to be
# face down (a view-face-down-how-* message).
view-face-down = { $artifact ->
    [yes] 裏向きの{ $power }/{ $toughness }のアーティファクト・クリーチャー（{ $how }）
   *[no] 裏向きの{ $power }/{ $toughness }のクリーチャー（{ $how }）
}
# The same with ward (rules 702.168b, 701.58a); $cost is the ward cost
# ("{2}").
view-face-down-ward = { $artifact ->
    [yes] 護法{ $cost }を持つ裏向きの{ $power }/{ $toughness }のアーティファクト・クリーチャー（{ $how }）
   *[no] 護法{ $cost }を持つ裏向きの{ $power }/{ $toughness }のクリーチャー（{ $how }）
}
# The same with a creature type the effect lists (rule 708.2).
view-face-down-subtype = { $artifact ->
    [yes] 裏向きの{ $power }/{ $toughness }の{ $kind }・アーティファクト・クリーチャー（{ $how }）
   *[no] 裏向きの{ $power }/{ $toughness }の{ $kind }・クリーチャー（{ $how }）
}
view-face-down-how-morph = 変異
view-face-down-how-disguise = 変装
view-face-down-how-manifest = 予示
view-face-down-how-cloak = 偽装
view-face-down-how-stated = 指定された特性
# A face-down permanent that is a land; $land is its basic land type.
view-face-down-land-type = 裏向きの土地（{ $land }）
# A face-down card whose kind isn't known.
view-face-down-card = 裏向きのカード
# The name of a face-down object (rule 708.2a: it has none).
view-face-down-creature = 裏向きのクリーチャー
view-face-down-land = 裏向きの土地
view-face-down-spell = 裏向きの呪文

## Effects on a permanent that end this turn (rule 514.2).

# P/T changes summed: $power and $toughness are signed numbers ("+2",
# "-1"), already written.
view-temporary-pt = { $power }/{ $toughness }
view-temporary-exile-instead-of-dying = 死亡するなら追放される
view-temporary-exile-instead-of-graveyard = 墓地に置かれるなら追放される
view-temporary-library-bottom-instead-of-graveyard = 墓地に置かれるならライブラリーの一番下に置かれる
view-temporary-prevent-combat-damage-to = これに与えられる戦闘ダメージは軽減される
view-temporary-prevent-next-damage = 次にこれに与えられる{ $count }点のダメージは軽減される
view-temporary-control-changed = コントロールが変更された
view-temporary-characteristics = 特性が変更された
view-temporary-switched = パワーとタフネスが入れ替わった
view-temporary-rules-text = 他のパーマネントのルール文章を持つ
view-temporary-regeneration-shield = 再生の盾
# A text-changing effect (rule 612.1): $from and $to are a color or
# subtype word.
view-temporary-text-changed = 文章変更：{ $from }→{ $to }
view-temporary-prevention-shield = ある発生源からのダメージは軽減される
view-temporary-prevent-combat-damage-dealt = これが与える戦闘ダメージは軽減される
view-temporary-prevent-damage-dealt = これが与えるダメージは軽減される
view-temporary-damage-cant-be-prevented = これのダメージは軽減できない
view-temporary-damage-to-it-fixed = これへのダメージは軽減も移し変えもできない
view-temporary-damage-from-it-fixed = これのダメージは軽減も移し変えもできない
view-temporary-copy = ターン終了時までコピーである
view-temporary-exile-as-it-resolves = 解決に際し追放される
view-temporary-exile-instead-of-leaving = 戦場を離れるなら追放される
view-temporary-additional-loyalty-activation = このターン、忠誠度能力をもう1回起動してもよい
view-temporary-loyalty-activations = このターン、忠誠度能力を{ $count }回起動してもよい

## Restrictions on a permanent this turn (rules 508.1, 509.1).

view-restriction-cant-block = ブロックできない
view-restriction-cant-attack-or-block = 攻撃もブロックもできない
view-restriction-cant-be-blocked = ブロックされない
# $what is a filter in the plural ("creatures with flying").
view-restriction-cant-be-blocked-by = { $what }によってはブロックされない
view-restriction-cant-transform = 変身できない
view-restriction-must-be-blocked-by-at-least = 可能ならクリーチャー{ $count }体以上によってブロックされなければならない
view-restriction-must-be-blocked-by = 可能なら{ $blockers }によってブロックされなければならない
view-restriction-attacks-each-combat = 可能なら各戦闘で攻撃する
view-restriction-all-able-to-block = これをブロックできるすべてのクリーチャーはこれをブロックする
view-restriction-block-additional = 各戦闘で追加で{ $count }体のクリーチャーをブロックできる
view-restriction-doesnt-untap = コントローラーのアンタップ・ステップにアンタップしない
view-restriction-must-be-blocked = 可能ならブロックされなければならない
view-restriction-max-attackers = 各戦闘で、{ $count }体を超えるクリーチャーはこれを攻撃できない
view-restriction-cant-attack = 攻撃できない
# $who is a player in words, or a view-who-* message.
view-restriction-cant-attack-player = { $who }を攻撃できない
view-restriction-cant-attack-player-or-planeswalkers = { $who }やそのプレイヤーがコントロールしているプレインズウォーカーを攻撃できない
view-restriction-attacks-player = 可能なら{ $who }を攻撃する
view-restriction-cant-attack-battles = バトルを攻撃できない
view-restriction-attacks-this-turn = 可能ならこのターンに攻撃する
view-restriction-attacks-player-this-turn = 可能ならこのターンに{ $who }を攻撃する
view-restriction-attacks-only-in-chosen-direction = 選ばれた方向で最も近い対戦相手と、そのプレイヤーがコントロールしているプレインズウォーカーのみを攻撃できる
view-restriction-cant-attack-player-condition = 条件を満たしていないプレイヤーを攻撃できない
view-restriction-max-blockers = { $count }体を超えるクリーチャーによってはブロックされない
# $what is a filter in the plural.
view-restriction-cant-attack-permanent = { $what }を攻撃できない
view-restriction-cant-block-creatures = { $what }をブロックできない
view-restriction-cant-become-untapped = アンタップ状態にならない
view-restriction-cant-phase-out = フェイズ・アウトできない
view-restriction-cant-crew = 機体に搭乗できない
view-restriction-cant-saddle = 乗騎に騎乗できない
view-restriction-cant-tap-for-teamwork = チームワークのためにタップできない
view-restriction-cant-tap-for-station = 駐留できない
view-restriction-cant-be-sacrificed = 生け贄に捧げられない
view-restriction-cant-be-beamed-up = 転送されない
# $count is how many other creatures must attack (block); $what is a
# filter for one of them.
view-restriction-cant-attack-unless-others = { $count ->
    [one] 他の{ $what }が攻撃しないかぎり攻撃できない
   *[other] 他のクリーチャーが{ $count }体以上攻撃しないかぎり攻撃できない
}
view-restriction-cant-block-unless-others = { $count ->
    [one] 他の{ $what }がブロックしないかぎりブロックできない
   *[other] 他のクリーチャーが{ $count }体以上ブロックしないかぎりブロックできない
}
view-restriction-attacks-only-alone = 単独でしか攻撃できない
view-restriction-min-blockers = { $count }体以上のクリーチャーによってしかブロックされない
view-restriction-all-must-block = 防御プレイヤーがコントロールするすべてのクリーチャーがブロックしない限りブロックされない
view-restriction-blocks-if-able = 可能ならブロックする
view-restriction-blocks-each-attacker = 可能なら攻撃しているクリーチャーそれぞれをブロックする
view-restriction-must-block = このターン、クリーチャーをブロックしなければならない
view-restriction-lethal-damage-only-from-one-source = 単一の発生源からの致死ダメージでのみ破壊される
view-restriction-cant-be-regenerated = 再生できない
view-restriction-assigns-no-combat-damage = 戦闘ダメージを割り振らない
view-restriction-abilities-cant-be-activated = 起動型能力は起動できない
view-restriction-block-any-number = 望む数のクリーチャーをブロックできる
view-restriction-block-as-though-reach = 到達を持つかのように{ $what }をブロックできる
view-restriction-block-as-though-no-shadow = シャドウを持つクリーチャーを、それがシャドウを持たないかのようにブロックできる
view-restriction-block-as-though-no-landwalk = 土地渡り能力を持つクリーチャーを、それがそれらの能力を持たないかのようにブロックできる
view-restriction-block-as-though-without = { $keyword }を持つクリーチャーを、それが{ $keyword }を持たないかのようにブロックできる
# $what is a filter with its article ("an Island").
view-restriction-cant-attack-unless-defender-controls = 防御プレイヤーが{ $what }をコントロールしていないかぎり攻撃できない
view-restriction-attacks-planeswalker = 可能なら{ $what }を攻撃する
view-restriction-cant-attack-unless-defender-poisoned = 防御プレイヤーが毒を受けていないかぎり攻撃できない
view-restriction-cant-attack-unless-defender-condition = 防御プレイヤーについての条件が満たされていないかぎり攻撃できない
view-restriction-attacks-if-any-attacks = { $what }が攻撃するなら、可能なら攻撃する
view-restriction-cant-be-turned-face-up = 表向きにできない
view-restriction-goaded = { $who }にけしかけられている
view-restriction-cant-become-suspected = 容疑をかけられない
view-restriction-cant-be-equipped = 装備されない

# Who a restriction names, when it's no one player.
view-who-any = いずれかのプレイヤー
view-who-chosen = 選ばれたプレイヤー
view-who-enchanted-player = エンチャントされているプレイヤー
# $player is a player in words.
view-who-opponent-of = { $player }の対戦相手

## The stack (queries::stack_view).

# A spell on the stack: $name is its card name.
view-stack-spell = { $name }
# A copy of a spell (rule 707.10).
view-stack-spell-copy = { $name }のコピー
# An activated or triggered ability on the stack: $source is its source's
# name.
view-stack-activated = { $source }の能力
view-stack-triggered = { $source }の誘発型能力
# An ability with no source (rule 702.179d: a player's speed ability).
view-stack-ability = 能力
