use crate::helpers::*;
use crate::ids::RIPCLAW_WRANGLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Ripclaw Wrangler: When this Vehicle enters, each opponent discards a card.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIPCLAW_WRANGLER, "Ripclaw Wrangler", "{3}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(
            Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
                .with_text("When this Vehicle enters, each opponent discards a card."),
        )
        .with_ability(Ability::crew(2))
}
