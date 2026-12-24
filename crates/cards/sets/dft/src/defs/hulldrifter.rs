use crate::ids::HULLDRIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hulldrifter: Flying
// When this Vehicle enters, draw two cards.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HULLDRIFTER, "Hulldrifter", "{3}{U}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(2))
                .with_text("When this Vehicle enters, draw two cards."),
        )
        .with_ability(Ability::crew(3))
}
