use crate::helpers::*;
use crate::ids::EXILED_BOGGART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Exiled Boggart: When this creature dies, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXILED_BOGGART,
        "Exiled Boggart",
        "{1}{B}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_dies(),
            vec![],
            discard_for(1, PlayerRef::Controller),
        )
        .with_text("When this creature dies, discard a card."),
    )
}
