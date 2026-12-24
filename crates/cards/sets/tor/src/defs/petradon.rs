use crate::helpers::*;
use crate::ids::PETRADON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Petradon: When this creature enters, exile two target lands.
// When this creature leaves the battlefield, return the exiled cards to the battlefield under their owners' control.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PETRADON, "Petradon", "{6}{R}{R}", &["Nightmare", "Beast"], 5, 6)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![target_land(), target_land()], Effect::ExileWithSource(Objects::EachTarget)).with_text("When this creature enters, exile two target lands."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled cards to the battlefield under their owners' control."))
    .with_ability(Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0)).with_text("{R}: This creature gets +1/+0 until end of turn."))
}
