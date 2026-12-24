use crate::ids::STRATUS_WALK;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stratus Walk: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has flying. (It can't be blocked except by creatures with flying or reach.)
// Enchanted creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRATUS_WALK,
        "Stratus Walk",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
