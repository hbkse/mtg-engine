use crate::ids::BOMAT_BAZAAR_BARGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bomat Bazaar Barge: When this Vehicle enters, draw a card.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOMAT_BAZAAR_BARGE, "Bomat Bazaar Barge", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this Vehicle enters, draw a card."),
        )
        .with_ability(Ability::crew(3))
}
