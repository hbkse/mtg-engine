# The effects shown by the players (queries::effects_view): durations,
# emblems, delayed triggers, effects on players.
#
# Values used throughout: $player is a player in words ("you", "your
# opponent", a name); $person is "you" when that player is the reader,
# else "other", for the verb's form; $whose is a player's possessive (an
# effects-possessive message); $name is a card name.

# A player's possessive: "your", "your opponent's", "Ann's".
effects-possessive = { $person ->
    [you] あなたの
   *[other] { $player }の
}

## How long an effect lasts (rule 611.2).

effects-duration-end-of-turn = ターン終了時まで
effects-duration-end-of-combat = 戦闘終了時まで
effects-duration-until-resolved = 解決中
effects-duration-rest-of-game = このゲームの残りの間
effects-duration-for-as-long-as = その期間が続く間
effects-duration-while-attached = { $name }がつけられているかぎり
effects-duration-until-next-turn = { $whose }次のターンまで
effects-duration-until-cast = { $name }が唱えられるまで
effects-duration-until-end-of-next-turn = { $whose }次のターンの終了時まで
effects-duration-while-on-battlefield = { $name }が戦場に残っているかぎり
effects-duration-until-turned-face-down = { $name }が裏向きになるまで
effects-duration-while-controlled = { $player }が{ $name }をコントロールし続けているかぎり
effects-duration-while-monarch = { $player }が統治者であるかぎり
effects-duration-while-matches = { $name }が今の状態であるかぎり
effects-duration-through-next-untap = { $whose }次のアンタップ・ステップの終了時まで
effects-duration-through-controller-untap = そのコントローラーの次のアンタップ・ステップの終了時まで
effects-duration-through-next-untaps = { $whose }次の{ $steps }回のアンタップ・ステップの終了時まで
effects-duration-through-controller-untaps = そのコントローラーの次の{ $steps }回のアンタップ・ステップの終了時まで
effects-duration-until-next-untap = { $whose }次のアンタップ・ステップまで
effects-duration-until-controller-untap = そのコントローラーの次のアンタップ・ステップまで
effects-duration-until-next-upkeep = { $whose }次のアップキープまで
effects-duration-until-end-of-next-upkeep = { $whose }次のアップキープの終了時まで
effects-duration-this-turn-and-next-turn = このターンと次のターンの間
effects-duration-until-a-player-casts = プレイヤーが{ $what }を唱えるまで
effects-duration-until-next-end-step = 次の終了ステップまで
effects-duration-during-next-turn = { $whose }次のターンの間
effects-duration-during-next-combat = { $whose }次の戦闘フェイズの間
effects-duration-during-added-combat = その追加の戦闘フェイズの間
effects-duration-while-it-resolves = { $name }の解決中
effects-duration-this-turn = このターン

## Abilities a player has (rule 113.1b), without their subject.

effects-player-cant-gain-life = ライフを得られない
effects-player-cant-get-counters = カウンターを得られない
effects-player-cant-get-counters-of-kind = { $kind }カウンターを得られない
effects-player-no-maximum-hand-size = 手札の上限がない
effects-player-cant-play-from-hand = 手札からカードをプレイできない
effects-player-any-type-for-one-mana-cost = 呪文１つのマナ・コストを支払うために、好きなタイプのマナであるかのようにマナを支払ってもよい
# $what is a filter with its article ("a creature spell").
effects-player-cant-cast = { $what }を唱えられない
effects-player-cant-play-lands = 土地をプレイできない
effects-player-cant-play-lands-from-graveyards = 墓地から土地をプレイできない
effects-player-cant-cast-from-graveyards = 墓地から呪文を唱えられない
effects-player-plays-from-other-graveyards = 他のプレイヤーの墓地から、自分の墓地にあるかのように土地をプレイし呪文を唱えてもよい
effects-player-cant-search-libraries = ライブラリーを探せない
effects-player-ignores-effect = 効果を無視する
effects-player-controls = { $whom }のコントロールを得る
effects-player-chooses-votes = プレイヤーの投票の内容を選ぶ
# An ability given to a player, as a sentence: $what is an
# effects-player-* message, $duration an effects-duration-* one.
effects-player-ability-text = { $player }は{ $duration }{ $what }。

## What a spell gains from an effect waiting for it (rule 611.2f).

effects-next-spell-cant-be-countered = 打ち消されない
effects-next-spell-flash = 瞬速を持っているかのように唱えてもよい
effects-next-spell-alternative-cost = マナ・コストを支払うのではなく次のコストで唱えてもよい：{ $cost }
effects-next-spell-gains-an-ability = 能力を得る
# $ability is the ability in words.
effects-next-spell-gains = { $ability }を得る
# $what is a filter without its article ("creature spell"); $gains is an
# effects-next-spell-* message.
effects-next-spell = { $player }がこのターン次に唱える{ $what }は{ $gains }。

## Labels and texts.

effects-label-next-spell = 次の呪文
effects-label-until-end-of-turn = ターン終了時まで
effects-label-emblem = 紋章
# Rule 114: $source is the name of what created the emblem.
effects-label-emblem-from = 紋章（{ $source }）
effects-label-delayed-trigger = 遅延誘発型能力
# An object's abilities, one per line: $first is the first, $rest the
# others (themselves an effects-ability-lines message).
effects-ability-lines =
    { $first }
    { $rest }

## Rule changes kept on a player (rule 500.11).

effects-label-extra-turn-after-next = 次のターンの後に追加ターン
effects-extra-turn-after-next = { $whose }次のターンの後に、{ $player }は追加の1ターンを行う。
effects-label-skips-turns = 次のターンを{ $count }回飛ばす
effects-skips-turns = { $player }は{ $whose }次のターンを{ $count }回飛ばす。
effects-label-skips-combats = 次の戦闘フェイズを{ $count }回飛ばす
effects-skips-combats = { $player }は{ $whose }次の戦闘フェイズを{ $count }回飛ばす。
# $step is a step's name ("upkeep step").
effects-label-skips-step = 次の{ $step }を飛ばす
effects-skips-step = { $player }は{ $whose }次の{ $step }を飛ばす。

## When a delayed triggered ability triggers (rule 603.7).

effects-at-next-end-step = 次の終了ステップの開始時に
effects-at-end-of-combat = 戦闘終了時に
effects-at-next-upkeep = 次のアップキープの開始時に
effects-at-next-cleanup = 次のクリンナップ・ステップの開始時に
effects-at-lose-control = { $player }がそれのコントロールを失ったとき
# $what is a filter with its article ("a creature spell").
effects-at-next-cast = { $player }がこのターン次に{ $what }を唱えたとき
effects-at-tap-for-mana = このターン、{ $player }がマナを引き出す目的で{ $what }をタップするたび
effects-at-anyone-taps-for-mana = このターン、いずれかのプレイヤーがマナを引き出す目的で{ $what }をタップするたび
effects-at-leaves = それが戦場を離れたとき
effects-at-dies-or-exiled = それが死亡するか追放されたとき
effects-at-dies = それが死亡したとき
effects-at-exiled = それが追放されたとき
effects-at-whenever = その出来事が起こるたび
effects-at-next-time = 次にその出来事が起こったとき
effects-at-end-step-of-next-turn = { $whose }次のターンの終了ステップの開始時に
effects-at-step-of-next-turn = { $whose }次のターンの{ $step }の開始時に
effects-at-step-of-next-turn-of-that-player = そのプレイヤーの次のターンの{ $step }の開始時に
effects-at-end-step-of-extra-turn = その追加ターンの終了ステップの開始時に
effects-at-beginning-of-added-combat = その追加の戦闘の開始時に
effects-at-next-end-step-of = { $whose }次の終了ステップの開始時に
effects-at-next-end-step-of-that-player = そのプレイヤーの次の終了ステップの開始時に
# A delayed trigger without printed text: $when is an effects-at-*
# message, $effect what it does in words.
effects-delayed-text = { $when }、{ $effect }。
