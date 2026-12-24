use crate::helpers::*;
use crate::ids::FATHOM_FLEET_BOARDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fathom Fleet Boarder: When this creature enters, you lose 2 life unless you control another Pirate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FLEET_BOARDER,
        "Fathom Fleet Boarder",
        "{2}{B}",
        &["Orc", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Pirate").other(),
            ))),
            lose(2, PlayerRef::Controller),
        ))
        .with_text("When this creature enters, you lose 2 life unless you control another Pirate."),
    )
}
