use crate::ids::FIERCE_EMPATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fierce Empath: When this creature enters, you may search your library for a creature card with mana value 6 or greater, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIERCE_EMPATH, "Fierce Empath", "{2}{G}", &["Elf"], 1, 1).with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(ObjectFilter::card_in_library() .with_type(Creature) .min_mana_value(6), 1, CardDestination::Hand)),
        }).with_text("When this creature enters, you may search your library for a creature card with mana value 6 or greater, reveal it, put it into your hand, then shuffle.")
    )
}
