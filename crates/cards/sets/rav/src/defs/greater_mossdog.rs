use crate::ids::GREATER_MOSSDOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Greater Mossdog: Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_MOSSDOG,
        "Greater Mossdog",
        "{3}{G}",
        &["Plant", "Dog"],
        3,
        3,
    )
    .with_ability(Ability::dredge(3))
}
