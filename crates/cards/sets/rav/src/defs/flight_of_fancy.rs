use crate::ids::FLIGHT_OF_FANCY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Flight of Fancy: Enchant creature
// When this Aura enters, draw two cards.
// Enchanted creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLIGHT_OF_FANCY,
        "Flight of Fancy",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(2)).with_text("When this Aura enters, draw two cards."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
}
