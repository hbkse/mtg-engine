use crate::helpers::*;
use crate::ids::SAILMONGER;
use mtg_engine_core::ability::{Ability, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sailmonger: {2}: Target creature gains flying until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAILMONGER, "Sailmonger", "{3}{U}", &["Human", "Monger"], 3, 3)
        .with_ability(
            // Rule 602.1b.
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{2}: Target creature gains flying until end of turn. Any player may activate this ability."),
        )
}
