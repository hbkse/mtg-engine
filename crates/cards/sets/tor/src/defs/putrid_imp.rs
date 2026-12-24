use crate::helpers::*;
use crate::ids::PUTRID_IMP;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Putrid Imp: Discard a card: This creature gains flying until end of turn.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PUTRID_IMP, "Putrid Imp", "{B}", &["Zombie", "Imp"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("Discard a card: This creature gains flying until end of turn."),
        )
        .with_ability(threshold_pump(1, 1))
        .with_ability(threshold_cant_block())
}
