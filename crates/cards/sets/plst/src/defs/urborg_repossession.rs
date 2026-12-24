use crate::helpers::*;
use crate::ids::URBORG_REPOSSESSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Urborg Repossession: Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
// Return target creature card from your graveyard to your hand. You gain 2 life. If this spell was kicked, return another target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URBORG_REPOSSESSION, "Urborg Repossession", "{B}")
        .with_ability(Ability::kicker("{1}{G}"))
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()),
                TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_own()
                        .other_than_target(0),
                )
                .if_kicked(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::gain_life(2),
                Effect::when(Condition::Kicked, Effect::ReturnToHand(Objects::Target(1))),
            ]),
        )
}
