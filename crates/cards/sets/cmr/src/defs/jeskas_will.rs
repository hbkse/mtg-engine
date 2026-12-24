use crate::helpers::*;
use crate::ids::JESKAS_WILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayUntil};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jeska's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Add {R} for each card in target opponent's hand.
// • Exile the top three cards of your library. You may play them this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JESKAS_WILL, "Jeska's Will", "{2}{R}")
        .modal(vec![
            (
                vec![TargetSpec::opponent()],
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Red,
                    filter: ObjectFilter::card_in_hand().controlled_by_target(0),
                }),
            ),
            (vec![], may_play_top(3, None, PlayUntil::EndOfTurn)),
        ])
        // Rules 700.2d / 601.2b: "you may choose both instead", judged as
        // the modes are chosen, while the spell is being cast.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
