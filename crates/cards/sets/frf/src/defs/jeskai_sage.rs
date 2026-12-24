use crate::ids::JESKAI_SAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jeskai Sage: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_SAGE,
        "Jeskai Sage",
        "{1}{U}",
        &["Human", "Monk"],
        1,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
