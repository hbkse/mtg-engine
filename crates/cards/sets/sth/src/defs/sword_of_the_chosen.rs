use crate::ids::SWORD_OF_THE_CHOSEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sword of the Chosen: {T}: Target legendary creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_THE_CHOSEN, "Sword of the Chosen", "{2}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::pump(Objects::Target(0), 2, 2),
            )
            .with_text("{T}: Target legendary creature gets +2/+2 until end of turn."),
        )
}
