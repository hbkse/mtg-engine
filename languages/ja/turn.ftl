# The turn: steps and phases (rule 500.1) and the turn tracker.

## Steps and phases, as rules text names them.

step-untap = アンタップ・ステップ
step-upkeep = アップキープ・ステップ
step-draw = ドロー・ステップ
step-precombat-main = 戦闘前メイン・フェイズ
step-beginning-of-combat = 戦闘開始ステップ
step-declare-attackers = 攻撃クリーチャー指定ステップ
step-declare-blockers = ブロック・クリーチャー指定ステップ
step-first-strike-combat-damage = 先制攻撃戦闘ダメージ・ステップ
step-combat-damage = 戦闘ダメージ・ステップ
step-end-of-combat = 戦闘終了ステップ
step-postcombat-main = 戦闘後メイン・フェイズ
step-end = 終了ステップ
step-cleanup = クリンナップ・ステップ

phase-beginning = 開始フェイズ
phase-precombat-main = 戦闘前メイン・フェイズ
phase-combat = 戦闘フェイズ
phase-postcombat-main = 戦闘後メイン・フェイズ
phase-ending = 最終フェイズ

## The turn tracker: short labels.

step-label-untap = アンタップ
step-label-upkeep = アップキープ
step-label-draw = ドロー
step-label-precombat-main = メイン1
step-label-beginning-of-combat = 戦闘開始
step-label-declare-attackers = 攻撃
step-label-declare-blockers = ブロック
step-label-first-strike-combat-damage = 先制攻撃
step-label-combat-damage = ダメージ
step-label-end-of-combat = 戦闘終了
step-label-postcombat-main = メイン2
step-label-end = 終了
step-label-cleanup = クリンナップ

phase-label-main = メイン{ $number }
phase-label-beginning = 開始
phase-label-combat = 戦闘
phase-label-ending = 最終

added-main-phase = 追加のメイン・フェイズ
added-beginning-phase = 追加の開始フェイズ
added-combat-phase = 追加の戦闘フェイズ
added-ending-phase = 追加の最終フェイズ
added-step = 追加の{ $step }

turn-extra-turn-next = { $more ->
    [0] 次は追加ターン：{ $player }
   *[other] 次は追加ターン：{ $player }、その後さらに{ $more }ターン
}
turn-mark-combats = 戦闘+{ $count }
turn-mark-extra-turn = 次は追加ターン
turn-day = 昼
turn-night = 夜
turn-citys-blessing = 都市の承認
turn-monarch = 統治者
turn-initiative = イニシアチブ
turn-enduring-story = 不朽の物語
turn-controlled-player = { $by }が{ $whose }決定をすべて行う
