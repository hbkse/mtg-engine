use crate::helpers::*;
use crate::ids::REIGN_OF_THE_PIT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reign of the Pit: Each player sacrifices a creature of their choice. Create an X/X black Demon creature token with flying, where X is the total power of the creatures sacrificed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REIGN_OF_THE_PIT, "Reign of the Pit", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            sacrifices(PlayerRef::EachPlayer, ObjectFilter::creature(), 1).named("sacrificed"),
            // Rule 608.2h: their powers as they last existed on the battlefield.
            Effect::sized_tokens(
                token("cns", token_ids::DEMON_X_X_BLACK),
                Amount::Fixed(1),
                Amount::Aggregate {
                    over: Objects::named("sacrificed"),
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        ]),
    )
}
