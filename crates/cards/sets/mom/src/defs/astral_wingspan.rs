use crate::ids::ASTRAL_WINGSPAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Astral Wingspan: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASTRAL_WINGSPAN,
        "Astral Wingspan",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
