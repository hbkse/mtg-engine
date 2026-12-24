use crate::helpers::*;
use crate::ids::FLEDGLING_IMP;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fledgling Imp: {B}, Discard a card: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLEDGLING_IMP, "Fledgling Imp", "{2}{B}", &["Imp"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{B}, Discard a card: This creature gains flying until end of turn."),
    )
}
