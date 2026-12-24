use crate::helpers::*;
use crate::ids::MOLTEN_GATEKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Molten Gatekeeper: Whenever another creature you control enters, this creature deals 1 damage to each opponent.
// Unearth {R} ({R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTEN_GATEKEEPER,
        "Molten Gatekeeper",
        "{2}{R}",
        &["Golem"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], each_opponent_damage(1)).with_text(
            "Whenever another creature you control enters, this creature deals 1 damage to each opponent.",
        ),
    )
    .with_ability(Ability::unearth("{R}"))
}
