# Pending decisions: what is decided and the labels of its options
# (queries/decision_words.rs, queries::pending_description, choice_labels).
#
# The words address the player deciding: "you" is that player. Values
# named $permanent, $card, $creature, $spell, $aura, $source are a card's
# name (or, when the reader can't see it, one of the decision-fallback-
# messages). $player is a player in words (player-you,
# player-your-opponent, or a name); $whose is the same as a possessive
# (decision-whose-*). $cards, $permanents, $objects are counted nouns
# (decision-count-*).
#
# 指示文は「～を選ぶ」のような常体（辞書形）で書き、補足文も常体で書く。

## Counted nouns, inside a decision's text.

decision-count-cards = カード{ $count }枚
decision-count-permanents = パーマネント{ $count }つ
decision-count-objects = オブジェクト{ $count }つ
# "up to 2 cards" in a range of cards to choose.
decision-count-up-to = 最大{ $cards }
decision-count-cards-range = カード{ $min }～{ $max }枚
# Chosen objects with a requirement on them together: "2 cards with total
# mana value 6 or less" ($requirement is a together- message of describe).
decision-objects-with = { $requirement }の{ $objects }
# "2 cards with different names", "cards that share a color".
decision-objects-that = { $requirement }{ $objects }

## The decision's source or a named object, when the reader can't see it.

decision-fallback-creature = そのクリーチャー
decision-fallback-object = オブジェクト
decision-fallback-card = カード
decision-fallback-the-card = そのカード
decision-fallback-permanent = パーマネント
decision-fallback-the-permanent = そのパーマネント
decision-fallback-aura = そのオーラ
decision-fallback-spell = その呪文
decision-fallback-copy = そのコピー
decision-fallback-source = その発生源

## Players.

# A player named by their name ($name, as the game knows them).
decision-player-named = { $name }
decision-whose-you = あなたの
decision-whose-player = { $player }の

## Turn structure and game rules.

decision-mulligan = 手札を維持するか、マリガンを行うかを選ぶ
decision-put-on-bottom = 手札から{ $cards }をライブラリーの一番下に置く
decision-put-on-bottom-detail = あなたはマリガンを行った後に手札を維持した。
decision-declare-attackers = 攻撃クリーチャーを指定する
decision-choose-attackers = 攻撃するクリーチャーを選ぶ
decision-divide-blockers = あなたのクリーチャーを望む数だけ、攻撃クリーチャーと同じ数の束に分ける
decision-divide-blockers-detail = 通常どおりブロックを指定して束を作る。その後、各束は無作為に攻撃クリーチャーに割り当てられる。
decision-declare-blockers = ブロック・クリーチャーを指定する
decision-declare-blockers-for = { $player }クリーチャーのブロックを指定する
decision-declare-blockers-for-detail = そのクリーチャーはあなたの選んだとおりにブロックする。ブロックは適正でなければならない。
decision-pay-cost-to-block = ブロックのためのコストを支払うか、拒否する
decision-pay-cost-to-block-detail = { $player }があなたのクリーチャーのブロックを選んだ。コストを支払うなら同じブロックを支払いとともに指定し、拒否するならブロック・クリーチャーを指定しない。拒否すると、{ $player }がもう一度選ぶ。
# $amount: the damage; $creature: the attacking creature.
decision-assign-combat-damage = { $creature }の{ $amount }点の戦闘ダメージを割り振る
decision-assign-combat-damage-detail = それと戦闘を行っているクリーチャーの間で割り振る。
# $trample: the player or planeswalker trample lets damage go to.
decision-assign-combat-damage-detail-trample = それと戦闘を行っているクリーチャーの間で割り振る。それぞれに致死ダメージを割り振ったなら、残りを{ $trample }に割り振ってもよい（トランプル）。
# $unblocked: what it may assign all its damage to as though unblocked.
decision-assign-combat-damage-detail-unblocked = それと戦闘を行っているクリーチャーの間で割り振るか、ブロックされていないかのようにそのすべてを{ $unblocked }に割り振る。
decision-assign-combat-damage-detail-trample-unblocked = それと戦闘を行っているクリーチャーの間で割り振る。それぞれに致死ダメージを割り振ったなら、残りを{ $trample }に割り振ってもよい（トランプル）。または、ブロックされていないかのようにそのすべてを{ $unblocked }に割り振る。
# $player: the defending player.
decision-assign-combat-damage-detail-divided = { $player }と、そのプレイヤーがコントロールする望む数のクリーチャーの間で望むように割り振るか、通常どおりに割り振る。
# $defender: what it is attacking, a player or planeswalker.
decision-assign-combat-damage-detail-one-creature = そのすべてを{ $defender }に割り振るか、そのすべてを防御プレイヤーがコントロールするクリーチャー１体に割り振る。
# $planeswalker: what it attacks; $loyalty: the damage that must be assigned to it first; $player: its controller.
decision-assign-combat-damage-detail-unblocked-over-planeswalker = { $planeswalker }に{ $loyalty }点を割り振ったなら、残りを{ $player }に割り振ってもよい（プレインズウォーカー越えトランプル）。
# $detail: one of the messages above, a sentence.
decision-assign-combat-damage-detail-over-planeswalker = { $detail }さらに{ $planeswalker }に{ $loyalty }点を割り振ったなら、残りを{ $player }に割り振ってもよい（プレインズウォーカー越えトランプル）。
decision-assign-combat-damage-detail-banding = { $detail }バンドにより、あなたが割り振る。
# $creature: an attacking creature whose damage another player assigns, but that its controller may assign in a way of its own.
decision-assign-damage-yourself = 能力が認めるとおりに、{ $creature }の戦闘ダメージを自分で割り振る？
# $player: who assigns it otherwise.
decision-assign-damage-yourself-detail = そうしないなら、{ $player }がそれを割り振る。
decision-discard = { $cards }を捨てる
decision-discard-up-to = 最大{ $cards }を捨てる
decision-discard-hand-size = あなたの手札が手札の上限を超えている。
# $name: the legendary permanents' name.
decision-legend-rule = 残す{ $name }を選ぶ
decision-legend-rule-detail = レジェンド・ルールにより、残りはオーナーの墓地に置かれる。
decision-note-was-there = すでに戦場にあった
decision-note-just-entered = 今戦場に出た
decision-note-just-gained-control = 今コントロールを得た
decision-note-just-became = 今{ $name }になった
decision-note-tapped = { $note }(タップ状態)
decision-trigger-targets = { $source }の能力の対象を選ぶ
decision-spell-targets = { $spell }の対象を選ぶ
decision-trigger-mode = { $source }の能力のモードを選ぶ
decision-label-no-more-modes = これ以上モードを選ばない
decision-look-at-hand-first = 先に対戦相手の手札を見る。
decision-enter-as-copy = { $permanent }が何のコピーとして戦場に出るかを選ぶ
decision-enter-as-copy-detail = 何も選ばなくてもよい。その場合、それはそれ自身として戦場に出る。
decision-face-up-as-copy = { $permanent }が表向きになるに際し、何のコピーになるかを選ぶ
decision-face-up-as-copy-detail = 何も選ばなくてもよい。その場合、それはそのままである。
# $step: the step or phase (step- messages of turn).
decision-may-skip-step = あなたの{ $step }を飛ばすかどうかを選ぶ
decision-may-skip-turn = あなたのターンを飛ばすかどうかを選ぶ
decision-label-skip-it = 飛ばす
decision-label-dont-skip-it = 飛ばさない
decision-untap-step = アンタップするパーマネントを選ぶ
decision-untap-step-limit = 効果により、それらのうち{ $count }つまでしかアンタップできない。
decision-enter-choose-object = { $permanent }が戦場に出るに際し、オブジェクトを1つ選ぶ
decision-attach-choose-object = { $permanent }がつくに際し、オブジェクトを1つ選ぶ
decision-enter-choose-objects = { $permanent }が戦場に出るに際し、オブジェクトを{ $count }つ選ぶ
decision-enter-choose-any-number = { $permanent }が戦場に出るに際し、オブジェクトを好きな数だけ選ぶ
decision-enter-choose-object-optional = 何も選ばないこともできる。
decision-enter-exiling = { $permanent }が戦場に出るに際し、追放するカードを選ぶ
decision-enter-exiling-up-to = 最大{ $count }枚。選ばなくてもよい。
decision-enter-exiling-any = 望む枚数。選ばなくてもよい。
decision-enter-exiling-at-least = 少なくとも{ $count }枚。
decision-enter-sacrificing = { $permanent }が戦場に出るに際し、生け贄に捧げるパーマネントを選ぶ
decision-enter-sacrificing-detail = 望む数。選ばなくてもよい。
decision-enter-revealing = { $permanent }が戦場に出るに際し、公開するカードを選ぶ
decision-enter-revealing-detail = 望む枚数。選ばなくてもよい。
decision-enter-only-if-sacrifice = { $permanent }を戦場に出すために生け贄に捧げるパーマネントを{ $count }つ選ぶ
decision-enter-only-if-discard = { $permanent }を戦場に出すために捨てるカードを{ $count }枚選ぶ
decision-enter-only-if-exile = { $permanent }を戦場に出すために追放する墓地のカードを{ $count }枚選ぶ
decision-enter-only-if-optional = 選ばない場合、それはオーナーの墓地に置かれる。
decision-choose-protector = { $permanent }の守護者を選ぶ
decision-choose-player-for = { $permanent }のためにプレイヤーを1人選ぶ
decision-choose-opponent-for = { $permanent }のために対戦相手を1人選ぶ
decision-choose-opponent-hand = 手札を見る対戦相手を1人選ぶ
decision-choose-enchanted = { $aura }がエンチャントするものを選ぶ
decision-choose-enchanted-detail = それは唱えられていないので、対象を取らない。
decision-miracle = 奇跡のために{ $card }を公開するかどうかを選ぶ
# $cost: the miracle cost's mana symbols ("{1}{W}").
decision-miracle-detail = そうしたなら、それを{ $cost }で唱えてもよい。
decision-reveal-drawn = { $card }を引く際に公開するかどうかを選ぶ
decision-label-reveal-it = 公開する
decision-label-dont-reveal-it = 公開しない
decision-choose-spell-mode = { $spell }のモードを選ぶ
# $player: who is casting the spell (the sentence's first word).
decision-choose-spell-mode-detail = { $player }がそれを唱えている。あなたがそのモードを選ぶ。
decision-assist = { $spell }の支払いを手伝いますか？
# $mana is generic mana: "{"{"}5{"}"}".
decision-assist-detail = { $player }がそれを唱えていて、助力を求めている。{ $mana }までの好きな点数を支払ってもよい。
decision-pay-assisted = { $spell }のために{ $mana }を支払う
decision-pay-assisted-detail = 支払わないなら、それは唱えられず、誰も何も支払わない。
decision-choose-mana-for-chosen-player = { $source }があなたに加えるマナの色を選ぶ
decision-choose-mana-for-chosen-player-detail = { $player }がそれを起動してあなたを選んだ。あなたがその色を選ぶ。
decision-change-roll = { $results }を出した。結果を変更しますか？
decision-ignore-roll = { $results }を出した。無視する出目を選ぶ
decision-ignore-other-players-roll = { $player }が{ $results }を出した。無視する出目を選ぶ
decision-reroll-stored = 保存された結果：{ $results }。振り直しますか？
decision-label-reroll-no-more = これ以上振り直さない
decision-label-keep-results = 結果を変えない
decision-label-ignore-roll = { $result }を無視する
decision-label-reroll = { $result }を振り直す
decision-label-change-result = { $card }：{ $from }を{ $to }にする
decision-label-exchange-with-power = { $card }：{ $from }と基本のパワー{ $to }を交換する
decision-label-exchange-with-toughness = { $card }：{ $from }と基本のタフネス{ $to }を交換する
decision-choose-sector = { $creature }の区画を選ぶ
decision-label-sector = { $sector ->
        [alpha] α
        [beta] β
       *[gamma] γ
    }
decision-choose-target-of-opponents-choice = { $source }の対象を選ぶ
decision-choose-target-of-opponents-choice-detail = { $player }がそれを唱えるか起動している。あなたがこの対象を選ぶ。
decision-opening-hand = 開始時の手札から、戦場に出た状態でゲームを開始するカードを選ぶ
decision-opening-hand-exile = { $card }が戦場に出た状態でゲームを開始した：あなたの手札からカードを{ $count }枚追放する
decision-prevention-shield = { $recipient }に与えられるダメージのうち、軽減の盾が軽減する{ $amount }点を選ぶ
decision-prevention-shield-detail = 複数の発生源が同時にダメージを与えようとしている。軽減するダメージ1点につき、その発生源を1回選ぶ。
decision-redirection-shield = { $recipient }に与えられるダメージのうち、移し替えの盾が移し替える{ $amount }点を選ぶ
decision-redirection-shield-detail = 複数の発生源が同時にダメージを与えようとしている。移し替えるダメージ1点につき、その発生源を1回選ぶ。
decision-prevention-shield-recipients = 軽減の盾が軽減するダメージ{ $amount }点を選ぶ
decision-redirection-shield-recipients = 移し替えの盾が移し替えるダメージ{ $amount }点を選ぶ
decision-shield-recipients-detail = それが守る複数のプレイヤーやパーマネントに同時にダメージが与えられようとしている。ダメージ1点につき、それが与えられるものを1回選ぶ。
decision-prevention-division = { $source }が与えようとしているダメージのうち、{ $card }が軽減する{ $amount }点の割り振りを選ぶ
decision-prevention-division-detail = それが守る複数のプレイヤーやパーマネントに同時にダメージを与えようとしている。軽減するダメージ1点につき、それが与えられるものを1回選ぶ。
decision-optional-prevention = { $source }が{ $recipient }に与えようとしているダメージのうち{ $amount }点を{ $card }で軽減するかどうかを選ぶ
decision-optional-prevention-detail = { $damage }点のダメージが与えられようとしている。
decision-label-prevent-it = 軽減する
decision-label-dont-prevent-it = 軽減しない

## "As this enters, choose ..." (rule 614.12a).

decision-enter-creature-type = { $permanent }のためにクリーチャー・タイプを1つ選ぶ
decision-enter-color = { $permanent }のために色を1色選ぶ
decision-enter-second-color = { $permanent }のために2つ目の色を1色選ぶ
decision-enter-card-name = { $permanent }のためにカード名を1つ選ぶ
decision-enter-nonland-card-name = { $permanent }のために土地でないカードの名前を1つ選ぶ
decision-enter-land-card-name = { $permanent }のために土地・カードの名前を1つ選ぶ
decision-enter-creature-card-name = { $permanent }のためにクリーチャー・カードの名前を1つ選ぶ
decision-enter-artifact-card-name = { $permanent }のためにアーティファクト・カードの名前を1つ選ぶ
decision-enter-nonbasic-land-card-name = { $permanent }のために基本でない土地・カードの名前を1つ選ぶ
decision-enter-not-basic-land-card-name = { $permanent }のために基本土地・カード以外のカードの名前を1つ選ぶ
decision-enter-nonartifact-nonland-card-name = { $permanent }のためにアーティファクトでも土地でもないカードの名前を1つ選ぶ
decision-enter-noncreature-nonland-card-name = { $permanent }のためにクリーチャーでも土地でもないカードの名前を1つ選ぶ
decision-enter-direction = { $permanent }のために左か右を選ぶ
decision-label-left = 左
decision-label-right = 右
decision-enter-odd-or-even = { $permanent }のために奇数か偶数を選ぶ
decision-label-even = 偶数
decision-label-odd = 奇数
decision-enter-pay-any-life = { $permanent }が戦場に出るに際し、支払うライフの量を選ぶ
decision-enter-becomes = { $permanent }が何になるかを選ぶ
# $life: the life to pay.
decision-enter-pay-life-or-tapped = { $life }点のライフを支払う。そうしないなら、{ $permanent }はタップ状態で戦場に出る
decision-label-pay-life = { $life }点のライフを支払う
decision-label-enter-tapped = タップ状態で戦場に出る
decision-enter-card-type = { $permanent }のためにカード・タイプを1つ選ぶ
decision-enter-basic-land-type = { $permanent }のために基本土地タイプを1つ選ぶ
decision-enter-land-type = { $permanent }のために土地タイプを1つ選ぶ
decision-enter-second-basic-land-type = { $permanent }のために2つ目の基本土地タイプを選ぶ
decision-enter-planeswalker-type = { $permanent }のためにプレインズウォーカー・タイプを1つ選ぶ
# $first, $second: the two anchor words, from the card's text.
decision-enter-anchor-word = { $permanent }のために{ $first }か{ $second }を選ぶ
decision-enter-anchor-word-unknown = { $permanent }の錨語を1つ選ぶ
decision-enter-abilities = { $permanent }のために能力を{ $count }つ選ぶ
decision-enter-tapped = { $permanent }をタップ状態で戦場に出しますか？
# $quality: what to behold ("a Dragon").
decision-enter-behold-or-tapped = { $quality }を誇示する。そうしないなら、{ $permanent }はタップ状態で戦場に出る
decision-enter-behold-or-tapped-any = 誇示する。そうしないなら、{ $permanent }はタップ状態で戦場に出る
decision-enter-behold-detail = 誇示するには、あなたの手札からそれを1枚公開するか、あなたがコントロールしているそれを1つ選ぶ。
decision-label-behold = 誇示する
decision-enter-reveal-or-tapped = あなたの手札から{ $quality }を公開する。そうしないなら、{ $permanent }はタップ状態で戦場に出る
decision-label-reveal = 公開する
decision-enter-riot = { $permanent }が+1/+1カウンター1個が置かれた状態で戦場に出るか、速攻を得るかを選ぶ
decision-enter-counter = { $permanent }が置かれた状態で戦場に出るカウンターの種類を選ぶ
decision-label-counter = { $counter }カウンター
decision-label-plus-one-counter = +1/+1カウンター
decision-enter-tribute = { $permanent }が戦場に出るに際し、それの上に+1/+1カウンター{ $count }個を置くかどうかを選ぶ（貢納）
decision-label-pay-tribute = それの上に+1/+1カウンター{ $count }個を置く
decision-label-decline-tribute = 貢納しない
decision-label-haste = 速攻
decision-enter-unleash = { $permanent }が追加の+1/+1カウンター1個が置かれた状態で戦場に出るかどうかを選ぶ（解鎖）
decision-label-no-counter = カウンターなし
decision-enter-number = { $permanent }のために{ $min }から{ $max }までの数を1つ選ぶ
decision-enter-number-at-least = { $permanent }のために{ $min }以上の数を1つ選ぶ
decision-enter-read-ahead-detail = それはその数の伝承カウンターが置かれた状態で戦場に出る。その数より小さい章はこのターン誘発しない。
# What a permanent may become (rule 208.2b): $characteristics are its
# power/toughness and types ("1/6 Wall"), $abilities what it gains.
decision-becomes-with = { $abilities }を持つ{ $characteristics }
decision-becomes-unchanged = 変更なし
# A power and toughness ("1/6").
decision-pt = { $power }/{ $toughness }
# Words of a type line side by side ("1/6 Wall").
decision-words-joined = { $first } { $rest }

## Choices an effect asks for as it resolves (rule 608.2d).

decision-discard-to-library = 捨てたカードのうち、代わりにあなたのライブラリーの一番上に置くものを選ぶ
decision-sacrifice-or-discard = パーマネント1つを生け贄に捧げるか、カード1枚を捨てる
decision-behold = 誇示するカードを1枚選ぶ
decision-behold-detail = あなたの手札から公開するか、あなたのパーマネントの中から選ぶ。
# $counters: "2 -1/-1 counters".
decision-blight = { $counters }を置く、あなたがコントロールしているクリーチャーを1体選ぶ
decision-blight-detail = 荒廃{ $count }。
# $what: the counted permanents, cards or objects.
decision-sacrifice = { $what }を生け贄に捧げる
# $position: decision-position-*; $whose: whose library.
decision-top-or-bottom = そのカードを{ $whose }ライブラリーの{ $position }か一番下に置く
decision-clash-top-or-bottom = 激突：{ $card }を{ $whose }ライブラリーの一番上に残すか一番下に置く
decision-position-top = 一番上
decision-position-second = 上から2番目
decision-position-third = 上から3番目
decision-position-nth = 上から{ $position }番目
decision-label-on-the-bottom = 一番下
decision-mutate-over = { $card }を{ $creature }の上と下のどちらに置いて変容するか選ぶ
decision-label-over = 上
decision-label-under = 下
decision-tap-any-number = タップするパーマネントを望む数だけ選ぶ
decision-cast-copy = { $card }のコピーを唱える
decision-cast-copy-free = { $card }のコピーをマナ・コストを支払うことなく唱える
decision-you-may-cast-it = それを唱えてもよい。
decision-you-may-play-it = それをプレイしてもよい。
decision-label-dont-cast-it = 唱えない
decision-cast-one-of-copies = コピーのうち1つを唱える
decision-without-paying-its-mana-cost = マナ・コストを支払うことなく。
decision-label-dont-cast = 唱えない
decision-cast-any-of = それらのカードを望む枚数唱える
decision-without-paying-their-mana-costs = それらのマナ・コストを支払うことなく。
decision-label-stop-casting = 唱えるのをやめる
decision-play-and-cast-any-of = それらのカードの中から土地をプレイし、呪文を唱える
decision-play-and-cast-any-of-free = 呪文はマナ・コストを支払うことなく唱え、土地はそれぞれあなたの土地のプレイ1回としてプレイする。
decision-play-and-cast-any-of-detail = 土地はそれぞれあなたの土地のプレイ1回としてプレイする。
decision-label-stop = やめる
decision-play-land-face = { $card }のどちらの面を土地としてプレイするか選ぶ
decision-label-dont-play = プレイしない
# Casting a card as an effect resolves. $card: its name (or
# decision-card-transformed); $cost: the cost paid ("{2}{R}", "{1} and
# discard a card").
decision-cast = { $card }を唱える
decision-play = { $card }をプレイする
decision-play-free = { $card }をマナ・コストを支払うことなくプレイする
decision-cast-free = { $card }をマナ・コストを支払うことなく唱える
decision-cast-for = { $card }を{ $cost }で唱える
decision-cast-with-additional-cost = { $card }を、他のコストに加えて{ $cost }を支払うことで唱える
decision-cast-for-miracle = { $card }をその奇跡コスト{ $cost }で唱える
decision-cast-for-madness = { $card }をそのマッドネス・コスト{ $cost }で唱える
decision-card-transformed = 変身した{ $card }
decision-card-face-down = 裏向きの{ $card }
decision-you-may-cast-it-or-hand = それを唱えてもよい。そうしないなら、それはあなたの手札に加わる。
decision-must-cast = 可能なら、それを唱えなければならない。
decision-must-play = 可能なら、それをプレイしなければならない。
decision-must-play-with-mana-from = 可能なら、それをプレイしなければならない。そのために起動できるのは{ $what }のマナ能力だけで、必要な分だけである。
decision-label-no-mana-for-it = そのためのマナ能力を起動しない
decision-label-cant-be-cast = それは唱えられない
decision-label-put-into-hand = それをあなたの手札に加える
decision-untap-up-to = 最大{ $permanents }をアンタップする
decision-separate-piles = カードを2つの束に分ける
decision-separate-into-piles = カードを{ $count }つの束に分ける：{ $pile }つ目の束にするカードを選ぶ
decision-separate-piles-at-random-detail = その後、{ $count }つの束のうち1つが無作為に選ばれる。
decision-separate-many-piles-detail = その後、{ $player }が{ $count }つの束のうち1つを選ぶ。
decision-separate-face-down-pile = 裏向きの束にするカードを選ぶ（残りは表向きの束になる）
# $player: who chooses (the sentence's first word).
decision-separate-piles-detail = その後、{ $player }がそのうち1つを選ぶ。
# $player: who chooses (the sentence's first word), once every player has separated theirs.
decision-separate-piles-chosen-later-detail = 各プレイヤーが束に分けた後、{ $player }がそのうち1つを選ぶ。
decision-choose-pile = 束を1つ選ぶ
# $chosen, $other: what becomes of each pile (decision-pile-*).
decision-choose-pile-detail = 選ばれた束は{ $chosen }。もう一方は{ $other }。
decision-pile-face-up = 表向きになる
decision-pile-stays = その場に残る
decision-pile-goes = { $destination }置かれる
decision-label-first-pile = 1つ目の束
decision-label-second-pile = 2つ目の束
decision-label-nth-pile = { $pile }つ目の束
decision-choose-pile-of-many-detail = 選ばれた束は{ $chosen }。残りの束は{ $other }。
# $until: how long (decision-until-*).
decision-grant-play = { $until }プレイしてもよいカードを最大{ $cards }選ぶ
decision-grant-cast = { $until }唱えてもよいカードを最大{ $cards }選ぶ
decision-until-end-of-turn = このターン
decision-until-end-of-your-next-turn = あなたの次のターンの終了時まで
decision-until-during-your-next-turn = あなたの次のターンの間
decision-until-while-exiled = それらが追放され続けているかぎり
decision-until-while-you-control-source = あなたがその発生源をコントロールし続けているかぎり
decision-until-while-source-on-battlefield = その発生源が戦場に残り続けているかぎり
decision-until-source-exiles-another = その発生源によって他のカードが追放されるまで
decision-until-your-next-end-step = あなたの次の終了ステップまで
decision-until-that-players-next-end-step = そのプレイヤーの次の終了ステップまで
decision-until-your-next-upkeep = あなたの次のアップキープまで
decision-until-your-next-turn = あなたの次のターンまで
decision-until-end-of-combat-on-your-next-turn = あなたの次のターンの戦闘終了時まで
# $counter: "a +1/+1 counter", "an oil counter".
decision-choose-objects-counter = { $counter }を置く{ $what }を選ぶ
decision-choose-objects-counter-removed = { $counter }を取り除く{ $what }を選ぶ
decision-choose-objects-up-to-counter = { $counter }を置く、最大{ $what }を選ぶ
decision-choose-objects-up-to-counter-removed = { $counter }を取り除く、最大{ $what }を選ぶ
decision-counter-noun = { $counter }カウンター
decision-choose-objects-per-type = パーマネント・タイプそれぞれにつき{ $what }を選ぶ
decision-choose-ring-bearer = あなたの指輪所持者にするクリーチャーを選ぶ
decision-vote = 投票する
decision-vote-for-another = { $whose }票を選ぶ
decision-vote-secretly = 投票は、すべての票が公開されるまで秘密にされる。
decision-choose-objects = { $what }を選ぶ
decision-choose-objects-up-to = 最大{ $what }を選ぶ
decision-fateseal = 運命封印{ $count }
decision-fateseal-detail = { $whose }ライブラリーの一番下に置くカードを選ぶ。残りは一番上に残る。
decision-scry = 占術{ $count }
decision-scry-detail = ライブラリーの一番下に置くカードを選ぶ。残りは一番上に残る。
decision-surveil = 諜報{ $count }
decision-surveil-detail = 墓地に置くカードを選ぶ。残りは一番上に残る。
# $destination: decision-destination-*.
decision-choose-cards = { $destination }置く{ $cards }を選ぶ
# $rest: what happens to the cards not chosen ("The rest are exiled.").
decision-choose-cards-ordered = { $rest }最初に選んだものが一番上になる。
decision-destination-hand = あなたの手札に
decision-destination-battlefield = 戦場に
decision-destination-battlefield-tapped = タップ状態で戦場に
decision-destination-graveyard = 墓地に
decision-destination-exile = 追放領域に
decision-destination-top-of-library = ライブラリーの一番上に
decision-destination-bottom-of-library-any-order = 好きな順番でライブラリーの一番下に
decision-destination-exile-face-down = 裏向きで追放領域に
decision-destination-battlefield-face-down = 裏向きで戦場に
decision-destination-battlefield-attached = それにつけた状態で戦場に
decision-destination-stay = 公開した状態で脇に
decision-destination-face-up = その場で表向きに
decision-rest-shuffle-library = その後、ライブラリーを切り直す。
decision-rest-bottom-random = 残りはライブラリーの一番下に無作為の順番で置かれる。
decision-rest-graveyard = 残りは墓地に置かれる。
decision-rest-exile = 残りは追放される。
decision-rest-hand = 残りはオーナーの手札に加わる。
decision-rest-bottom-any = 残りはライブラリーの一番下に望む順番で置かれる。
decision-from-outside-game = あなたの手札に加える、ゲームの外部にあるあなたがオーナーであるカードを1枚選ぶ
decision-from-outside-game-up-to = あと{ $count }枚まで、1枚ずつ持ち込める。
decision-from-outside-game-to-top = あなたのライブラリーの一番上に置く、ゲームの外部にあるあなたがオーナーであるカードを1枚選ぶ
decision-from-outside-game-or-objects = あなたの手札に加える、ゲームの外部にあるあなたがオーナーであるカードか、示されたカードを1枚選ぶ
decision-from-outside-game-or-objects-to-top = あなたのライブラリーの一番上に置く、ゲームの外部にあるあなたがオーナーであるカードか、示されたカードを1枚選ぶ
decision-label-choose-none = 何も選ばない
decision-reveal-from-outside-game = ゲームの外部にある、あなたがオーナーであり、それぞれ異なる名前を持つカードを最大{ $cards }公開する
# $player: who chooses (the sentence's first word).
decision-reveal-from-outside-game-detail = その後、{ $player }がそのうち1枚を選び、それをあなたの手札に加える。
decision-label-reveal-none = 何も公開しない
decision-label-stop-revealing = 公開をやめる
decision-choose-revealed = { $whose }手札に加える、公開されたカードを1枚選ぶ
decision-search = { $cards }を探す
decision-search-detail = 1枚ずつ選ぶ。
decision-search-detail-different-names = それぞれ異なる名前を持つように、1枚ずつ選ぶ。
decision-label-find-nothing = 何も見つけない
decision-choose-found = 見つけたカードのうち、{ $whose }手札に加えるものをさらに{ $count }枚選ぶ
decision-rest-shuffled-into-library = 残りはライブラリーに加えて切り直される。
decision-remove-counters = { $permanent }から取り除くカウンターを選ぶ
decision-move-counters = { $from }から{ $to }へ移動させるカウンターを選ぶ
decision-label-move-none = 何も移動させない
decision-label-move = { $counters }を移動させる
decision-label-remove-none = 何も取り除かない
# $counters: the counters removed ("a +1/+1 counter and 2 oil counters").
decision-label-remove = { $counters }を取り除く
decision-counter-kind = { $permanent }の上に置かれているカウンターの種類を1つ選ぶ
decision-counter-kind-optional = { $permanent }の上にもう1個置くカウンターの種類を1つ選ぶか、選ばない
decision-counter-kind-detail = それはその種類のカウンターをもう1個得る。
decision-counter-kind-move = { $onto }の上に移動させる、{ $permanent }の上に置かれているカウンターの種類を1つ選ぶ
decision-counter-kind-move-detail = その種類のカウンターが移動する。
decision-attack-target = { $creature }が攻撃するものを選ぶ
decision-fight = { $creature }と格闘を行うものを選ぶ
decision-damage-recipient = ダメージを与えるプレイヤーかプレインズウォーカーを選ぶ
decision-change-text = 変更する単語と、それを何に変えるかを選ぶ
# $from, $to: the word replaced and its replacement ("red to blue").
decision-label-change-text = { $from }を{ $to }に
decision-change-creature-type = 置き換えるクリーチャー・タイプを選ぶ
decision-change-creature-type-to = { $kind }に置き換えるクリーチャー・タイプを選ぶ
# $kind: the creature type being replaced.
decision-change-creature-type-from = { $kind }と置き換えるクリーチャー・タイプを選ぶ
# $kinds: the creature types it can't become ("Elf or Goblin").
decision-change-creature-type-not = { $kinds }にはできない。
decision-creature-type = クリーチャー・タイプを1つ選ぶ
# $options: the creature types to choose among ("Elf, Goblin or Merfolk").
decision-choose-among = { $options }のいずれかを選ぶ
decision-choose-secretly = あなたの選択は公開されるまで秘密にされる。
decision-card-name = カード名を1つ選ぶ
decision-nonland-card-name = 土地でないカードの名前を1つ選ぶ
decision-land-card-name = 土地・カードの名前を1つ選ぶ
decision-creature-card-name = クリーチャー・カードの名前を1つ選ぶ
decision-artifact-card-name = アーティファクト・カードの名前を1つ選ぶ
decision-nonbasic-land-card-name = 基本でない土地・カードの名前を1つ選ぶ
decision-not-basic-land-card-name = 基本土地・カード以外のカードの名前を1つ選ぶ
decision-nonartifact-nonland-card-name = アーティファクトでも土地でもないカードの名前を1つ選ぶ
decision-noncreature-nonland-card-name = クリーチャーでも土地でもないカードの名前を1つ選ぶ
decision-color = 色を1色選ぶ
decision-card-type = カード・タイプを1つ選ぶ
decision-friend-or-foe = { $player }が友か敵かを選ぶ
decision-friend = 友
decision-foe = 敵
decision-permanent-type = パーマネント・タイプを1つ選ぶ
decision-colors = 1色以上の色を選ぶ
decision-colors-detail = どの組み合わせでもよい。
decision-number = { $min }から{ $max }までの数を1つ選ぶ
decision-number-at-least = { $min }以上の数を1つ選ぶ
decision-number-among = 数を1つ選ぶ
decision-label-number = { $number }
decision-number-guess = { $player }が選んだ数を推測する
# $least: the lowest bid that tops the high bid.
decision-bid-life = { $least }点以上のライフを入札するか、0を選んで現在の最高入札を受け入れる
# $whose: whose the high bid is (the sentence's first word; decision-whose-*).
decision-bid-life-detail = 現在の最高入札は{ $whose }{ $high }点。最高入札者はその点数のライフを失う。
decision-label-let-bid-stand = 受け入れる
decision-activate-mana-abilities = これらのパーマネントそれぞれのマナ能力を1つ起動する
# $count: how many permanents are left.
decision-activate-mana-abilities-detail = 残りのパーマネント：{ $count }個
decision-choose-dungeon = 探索するダンジョンを選ぶ
decision-choose-room = { $dungeon }の次の部屋を選ぶ
decision-fallback-the-dungeon = そのダンジョン
decision-basic-land-type = 基本土地タイプを1つ選ぶ
decision-land-type = 土地タイプを1つ選ぶ
decision-planeswalker-type = プレインズウォーカー・タイプを1つ選ぶ
decision-nonbasic-land-type = 基本でない土地タイプを1つ選ぶ
decision-divide-damage = { $source }の{ $amount }点のダメージを割り振る
decision-divide-damage-detail = 提示されたクリーチャーやプレインズウォーカーやバトルのうち、望む数のものに割り振る。
decision-distribute-counters = { $counters }を、提示されたパーマネントのうち望む数のものに割り振る
decision-hybrid-mana = 加えるマナの種類を選ぶ
# $mana: a kind of mana ("red").
decision-label-mana = { $mana }マナ
decision-order-timestamps = 同時に戦場に出たパーマネントの順番を決める
decision-order-timestamps-detail = 最初に選んだものが最も早いタイムスタンプを得る。
decision-order-cards-bottom = ライブラリーの一番下に置くカードの順番を決める
decision-order-cards-top = ライブラリーの一番上に置くカードの順番を決める
decision-order-cards-graveyard = あなたの墓地に置かれるカードの順番を決める
decision-order-cards-detail = 最初に選んだものが一番上になる。
decision-arrange-graveyard = あなたの墓地にあるカードを好きな順番に並べ替える
decision-library-positions = あなたのライブラリーの一番上に置くカードを選ぶ
decision-library-positions-detail = 最初に選んだものが一番上になる。残りは一番下に置かれる。
decision-library-positions-bottom = あなたのライブラリーの一番下に置くカードの順番を決める
decision-library-positions-bottom-detail = 最初に選んだものが最も上になる。
decision-choose-one = 1つを選ぶ
# An optional replacement effect (rule 614.1a): $source, its card's name;
# $instead, what it would do (decision-instead-*).
decision-apply-replacement = { $source }：{ $instead }
decision-instead-token-copies = 代わりにそれのコピーであるトークンをその数だけ生成する
decision-instead-copies-of-chosen = 代わりに{ $what }1つを選び、それのコピーであるトークンをその数だけ生成する
decision-instead-double = 代わりにその2倍の数にする
# $token: the token's name.
decision-instead-tokens = 代わりに{ $token }・トークンをその数だけ生成する
decision-instead-other-tokens = 代わりに他のトークンを生成する
decision-instead-apply = 代わりにそれを適用する
decision-instead-exile = 代わりにそれを追放する
decision-instead-shuffle-into-library = 代わりにそれをオーナーのライブラリーに加えて切り直す
decision-instead-top-of-library = 代わりにそれをオーナーのライブラリーの一番上に置く
decision-instead-bottom-of-library = 代わりにそれをオーナーのライブラリーの一番下に置く
decision-instead-to-hand = 代わりにそれをオーナーの手札に戻す
decision-instead-your-control = 代わりにそれをあなたのコントロール下で戦場に出す
# An optional replacement of being put into a graveyard (rules 614.1a,
# 616.1): $card, the card's name; $instead, what it would do
# (decision-instead-*).
decision-optional-replacement = { $card }が墓地に置かれる：{ $instead }か？
decision-optional-redirection = { $source }が{ $recipient }に{ $amount }点のダメージを与えようとしている：代わりに{ $to }に与えるか？
decision-apply-replacement-detail = この置換効果を適用してもよい。
decision-apply-replacement-ways-detail = この置換効果を、これらのうちいずれかの方法で適用してもよい。
decision-label-dont-apply-it = 適用しない
decision-label-yes = はい
decision-label-no = いいえ
decision-proliferate = 増殖
decision-proliferate-detail = カウンターが置かれているパーマネントやプレイヤーを望む数だけ選ぶ。それぞれ、すでに置かれている各種類のカウンターをもう1個ずつ得る。
decision-choose-cost = 支払うコストを選ぶ
decision-label-pay = 支払う
decision-label-dont-pay = 支払わない
# A cost paid as an effect resolves (rule 118.12), in parts joined as a
# list: $mana is mana symbols ("{2}{U}"), $life an amount of life.
# 各部分はリストとして「と」でつながるので、名詞句（～の支払い）で書く。
decision-pay-cost = コストを支払う
decision-pay-part-mana = { $mana }の支払い
decision-pay-part-any-amount-of = 好きな量の{ $mana }の支払い（{ $mana }のマナのみ）
decision-pay-part-any-number-of-times = { $mana }を好きな回数支払う
decision-pay-part-waterbend = { $mana }の水操り
decision-pay-part-life = { $life }点のライフの支払い
# Life after mana: "pay {2} and 3 life".
decision-pay-part-and-life = { $life }点のライフの支払い
decision-pay-part-exile-from-graveyard = あなたの墓地からの{ $cards }の追放
decision-pay-part-collect-evidence = 証拠{ $amount }の収集
decision-pay-part-sacrifice = { $permanent }の生け贄
decision-pay-part-sacrifice-some-of = { $permanents }のうち{ $count }つの生け贄
decision-pay-part-discard = { $cards }の捨て札
decision-pay-part-exile = { $cards }の追放
decision-pay-or-countered = 支払わない場合、{ $item }は打ち消されます。
# New targets for a spell or ability (rules 115.7, 707.10c). $what: the
# spell's name, decision-ability-of or decision-copy-of; $targets: what it
# targets now; $count: how many targets.
decision-new-targets = 新しい対象を選ぶ
decision-new-targets-for = { $what }の新しい対象を選ぶ
decision-new-target-must = { $what }の新しい対象を選ぶ
decision-ability-of = { $source }の能力
decision-copy-of = { $spell }のコピー
decision-new-targets-none = それは対象を持たない。
decision-new-targets-none-must = それは対象を持たない。その対象は他の適正な対象に変更されなければならない。
decision-new-targets-must = それは{ $targets }を対象としている。その対象は他の適正な対象に変更されなければならない。
decision-new-targets-keep = それは{ $targets }を対象としている。その対象をそのままにしてもよい。
