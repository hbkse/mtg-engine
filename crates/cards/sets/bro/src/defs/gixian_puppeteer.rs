use crate::helpers::*;
use crate::ids::GIXIAN_PUPPETEER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gixian Puppeteer: Whenever you draw your second card each turn, each opponent loses 2 life and you gain 2 life.
// When this creature dies, return another target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIXIAN_PUPPETEER,
        "Gixian Puppeteer",
        "{3}{B}",
        &["Phyrexian", "Warlock"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::draws(Who::You, Some(2)), vec![], drain(2))
            .with_text("Whenever you draw your second card each turn, each opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_mana_value(3)
                    .other(),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When this creature dies, return another target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
