use crate::helpers::*;
use crate::ids::PRIMEVAL_HERALD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Primeval Herald: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Whenever this creature enters or attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIMEVAL_HERALD, "Primeval Herald", "{3}{G}", &["Elf", "Scout"], 3, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
            },
        ).with_text("Whenever this creature enters or attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."))
}
