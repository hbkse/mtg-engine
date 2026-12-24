use crate::helpers::*;
use crate::ids::TITANS_NEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Titans' Nest: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// Exile a card from your graveyard: Add {C}. Spend this mana only to cast a spell that's one or more colors without {X} in its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TITANS_NEST, "Titans' Nest", "{1}{B}{G}{U}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
                .with_text("At the beginning of your upkeep, surveil 1."),
        )
        .with_ability(mana_ability(
            vec![Cost::ExileMatching(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: Some(ManaRestriction {
                    spells: Some(
                        ObjectFilter::spell()
                            .with(Predicate::ColorCountAmount {
                                min: Some(Box::new(Amount::Fixed(1))),
                                max: None,
                            })
                            .with(!Predicate::XInManaCost),
                    ),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
