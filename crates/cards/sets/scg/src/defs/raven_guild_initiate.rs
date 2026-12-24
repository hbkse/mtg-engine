use crate::helpers::*;
use crate::ids::RAVEN_GUILD_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Raven Guild Initiate: Morph—Return a Bird you control to its owner's hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVEN_GUILD_INITIATE,
        "Raven Guild Initiate",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .with_ability(Ability::morph_with(vec![Cost::return_permanent(of_type(
        "Bird",
    ))]))
}
