use crate::helpers::*;
use crate::ids::SOUL_TRANSFER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Transfer: Choose one. If you control an artifact and an enchantment as you cast this spell, you may choose both instead.
// • Exile target creature or planeswalker.
// • Return target creature or planeswalker card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_TRANSFER, "Soul Transfer", "{1}{B}{B}")
        .modal(vec![
            (
                vec![TargetSpec::creature_or_planeswalker()],
                Effect::exile(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ])
        // Rules 700.2d / 601.2b: "you may choose both instead", judged as
        // the modes are chosen, while the spell is being cast.
        .choosing_more_if(
            Condition::All(vec![
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                    1,
                ),
            ]),
            1,
            2,
        )
}
