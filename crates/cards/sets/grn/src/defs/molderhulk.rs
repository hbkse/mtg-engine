use crate::helpers::*;
use crate::ids::MOLDERHULK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molderhulk: Undergrowth — This spell costs {1} less to cast for each creature card in your graveyard.
// When this creature enters, return target land card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLDERHULK,
        "Molderhulk",
        "{7}{B}{G}",
        &["Fungus", "Zombie"],
        6,
        6,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Land),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature enters, return target land card from your graveyard to the battlefield."),
    )
}
