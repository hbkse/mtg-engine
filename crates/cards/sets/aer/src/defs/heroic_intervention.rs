use crate::ids::HEROIC_INTERVENTION;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Heroic Intervention: Permanents you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the permanents it affects are fixed as it resolves.
    let yours = || Objects::Matching(ObjectFilter::permanent().you_control());
    CardDefinition::instant(HEROIC_INTERVENTION, "Heroic Intervention", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(yours(), Hexproof),
            Effect::gain_keyword(yours(), Indestructible),
        ]),
    )
}
