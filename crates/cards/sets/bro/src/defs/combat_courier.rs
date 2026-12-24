use crate::helpers::*;
use crate::ids::COMBAT_COURIER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Combat Courier: {2}, Sacrifice this creature: Draw a card.
// Unearth {U} ({U}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBAT_COURIER,
        "Combat Courier",
        "{1}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
    .with_ability(Ability::unearth("{U}"))
}
