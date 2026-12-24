use crate::helpers::*;
use crate::ids::RUSHING_RIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rushing River: Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell.)
// Return target nonland permanent to its owner's hand. If this spell was kicked, return another target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSHING_RIVER, "Rushing River", "{2}{U}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )]))
        .spell(
            // Rules 115.3 / 601.2c: "another", and only if kicked.
            vec![
                TargetSpec::object(nonland_permanent()),
                TargetSpec::object(nonland_permanent()).if_kicked(),
            ],
            // Rule 608.2c: one, then the other.
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::ReturnToHand(Objects::Target(1))),
            ]),
        )
}
