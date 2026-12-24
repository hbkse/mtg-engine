use crate::helpers::*;
use crate::ids::SINISTER_CONCOCTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sinister Concoction: {B}, Pay 1 life, Mill a card, Discard a card, Sacrifice this enchantment: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SINISTER_CONCOCTION, "Sinister Concoction", "{B}").with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::PayLife(1),
                Cost::Mill(1),
                Cost::DiscardCard,
                Cost::SacrificeThis,
            ],
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}, Pay 1 life, Mill a card, Discard a card, Sacrifice this enchantment: Destroy target creature."),
    )
}
