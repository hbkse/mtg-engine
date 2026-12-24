use crate::helpers::*;
use crate::ids::HARMONIZED_CRESCENDO;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Harmonized Crescendo: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose a creature type. Draw a card for each permanent you control of that type.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARMONIZED_CRESCENDO, "Harmonized Crescendo", "{4}{U}{U}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::permanent().you_control().chosen_type()),
                },
            ]),
        )
}
