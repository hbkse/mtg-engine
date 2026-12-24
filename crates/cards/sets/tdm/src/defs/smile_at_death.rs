use crate::helpers::*;
use crate::ids::SMILE_AT_DEATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smile at Death: At the beginning of your upkeep, return up to two target creature cards with power 2 or less from your graveyard to the battlefield. Put a +1/+1 counter on each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SMILE_AT_DEATH, "Smile at Death", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_power(2))
                .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::EachTarget,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }.named("entered"),
                plus_one(Objects::named("entered"), 1),
            ]),
        )
        .with_text("At the beginning of your upkeep, return up to two target creature cards with power 2 or less from your graveyard to the battlefield. Put a +1/+1 counter on each of those creatures."),
    )
}
