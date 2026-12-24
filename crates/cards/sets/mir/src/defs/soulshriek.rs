use crate::helpers::*;
use crate::ids::SOULSHRIEK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soulshriek: Target creature you control gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard. Sacrifice that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOULSHRIEK, "Soulshriek", "{B}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creature_card_in_your_graveyard()),
                toughness: Amount::Fixed(0),
            },
            at_next_end_step(Effect::sacrifice(Objects::Target(0))),
        ]),
    )
}
