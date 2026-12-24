use crate::helpers::*;
use crate::ids::PHYREXIAN_VAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Vault: {2}, {T}, Sacrifice a creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_VAULT, "Phyrexian Vault", "{3}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, {T}, Sacrifice a creature: Draw a card."),
    )
}
