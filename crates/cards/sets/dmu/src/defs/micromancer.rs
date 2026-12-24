use crate::ids::MICROMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Micromancer: When this creature enters, you may search your library for an instant or sorcery card with mana value 1, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICROMANCER,
        "Micromancer",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::when_enters(Effect::Optional {
        effect: Box::new(Effect::search_library(ObjectFilter::card_in_library() .any_type(&[Instant, Sorcery]) .mana_value(1), 1, CardDestination::Hand)),
    }).with_text("When this creature enters, you may search your library for an instant or sorcery card with mana value 1, reveal it, put it into your hand, then shuffle."))
}
