use crate::ids::PATHFINDING_AXEJAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pathfinding Axejaw: When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATHFINDING_AXEJAW,
        "Pathfinding Axejaw",
        "{3}{G}",
        &["Dinosaur"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
