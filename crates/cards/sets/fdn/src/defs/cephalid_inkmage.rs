use crate::helpers::*;
use crate::ids::CEPHALID_INKMAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cephalid Inkmage: When this creature enters, surveil 3. Threshold — This creature can't be blocked as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_INKMAGE,
        "Cephalid Inkmage",
        "{2}{U}",
        &["Octopus", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::when_enters(Effect::surveil(3)).with_text("When this creature enters, surveil 3. (Look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)"))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
