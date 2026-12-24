use crate::helpers::*;
use crate::ids::EXORCIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exorcist: {1}{W}, {T}: Destroy target black creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXORCIST, "Exorcist", "{W}{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Black),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{1}{W}, {T}: Destroy target black creature."),
        )
}
