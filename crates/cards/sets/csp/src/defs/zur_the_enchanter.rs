use crate::ids::ZUR_THE_ENCHANTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Zur the Enchanter: Flying
// Whenever Zur attacks, you may search your library for an enchantment card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUR_THE_ENCHANTER,
        "Zur the Enchanter",
        "{1}{W}{U}{B}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Enchantment)
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            )),
        })
        .with_text("Whenever Zur attacks, you may search your library for an enchantment card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
