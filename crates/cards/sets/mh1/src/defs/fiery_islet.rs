use crate::ids::FIERY_ISLET;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaCost, ManaType::*};

// Fiery Islet: {T}, Pay 1 life: Add {U} or {R}.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(FIERY_ISLET, "Fiery Islet")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: vec![Blue, Red],
                    count: 1,
                }),
            )
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(ManaCost::parse("{1}").unwrap()),
                    Cost::Tap,
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice this land: Draw a card."),
        )
}
