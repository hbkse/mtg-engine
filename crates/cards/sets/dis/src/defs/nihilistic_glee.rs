use crate::helpers::*;
use crate::ids::NIHILISTIC_GLEE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Nihilistic Glee: {2}{B}, Discard a card: Target opponent loses 1 life and you gain 1 life.
// Hellbent — {1}, Pay 2 life: Draw a card. Activate only if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NIHILISTIC_GLEE, "Nihilistic Glee", "{2}{B}{B}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::DiscardCard],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    lose(1, PlayerRef::Target(0)),
                    Effect::gain_life(1),
                ]),
            )
            .with_text("{2}{B}, Discard a card: Target opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(hellbent()),
                text: Some("Hellbent — {1}, Pay 2 life: Draw a card. Activate only if you have no cards in hand.".into()),
                ..ActivatedAbility::new(
                    vec![mana("{1}"), Cost::PayLife(2)],
                    vec![],
                    Effect::draw(1),
                )
            }),
        )
}
