use crate::ids::RIPJAW_RAPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ripjaw Raptor: Enrage — Whenever this creature is dealt damage, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPJAW_RAPTOR,
        "Ripjaw Raptor",
        "{2}{G}{G}",
        &["Dinosaur"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, draw a card."),
    )
}
