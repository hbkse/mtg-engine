use crate::ids::NOOSE_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Noose Constrictor: Reach
// Discard a card: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOOSE_CONSTRICTOR,
        "Noose Constrictor",
        "{1}{G}",
        &["Snake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(1, 1))
            .with_text("Discard a card: This creature gets +1/+1 until end of turn."),
    )
}
