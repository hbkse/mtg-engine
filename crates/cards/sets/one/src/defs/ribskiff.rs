use crate::ids::RIBSKIFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ribskiff: Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// When this Vehicle enters, draw a card.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIBSKIFF, "Ribskiff", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::toxic(2))
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this Vehicle enters, draw a card."),
        )
        .with_ability(Ability::crew(3))
}
