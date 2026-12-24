use crate::helpers::*;
use crate::ids::NARCISSISM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Narcissism: {G}, Discard a card: Target creature gets +2/+2 until end of turn.
// {G}, Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NARCISSISM, "Narcissism", "{2}{G}")
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::DiscardCard],
                vec![TargetSpec::creature()],
                Effect::pump(0, 2, 2),
            )
            .with_text("{G}, Discard a card: Target creature gets +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::pump(0, 2, 2),
            )
            .with_text(
                "{G}, Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.",
            ),
        )
}
