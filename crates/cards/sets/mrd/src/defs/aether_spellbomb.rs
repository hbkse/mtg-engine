use crate::helpers::*;
use crate::ids::AETHER_SPELLBOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Aether Spellbomb: {U}, Sacrifice this artifact: Return target creature to its owner's hand.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHER_SPELLBOMB, "Aether Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{U}, Sacrifice this artifact: Return target creature to its owner's hand."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Sacrifice this artifact: Draw a card."),
        )
}
