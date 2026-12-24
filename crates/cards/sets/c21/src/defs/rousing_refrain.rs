use crate::ids::ROUSING_REFRAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
// Rousing Refrain: Add {R} for each card in target opponent's hand. Until end of turn, you don't lose this mana as steps and phases end. Exile Rousing Refrain with three time counters on it.
// Suspend 3—{1}{R} (Rather than cast this card from your hand, you may pay {1}{R} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROUSING_REFRAIN, "Rousing Refrain", "{3}{R}{R}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ProduceMana {
                    mana: ManaProduce::Per {
                        mana: ManaType::Red,
                        filter: ObjectFilter::card_in_hand()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    },
                    restriction: None,
                    rider: None,
                    persistent: true,
                },
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{1}{R}")
}
