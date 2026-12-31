use crate::helpers::*;
use crate::ids::AATCHIK_EMERALD_RADIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aatchik, Emerald Radian: When Aatchik enters, create a 1/1 green Insect creature token for each artifact and/or creature card in your graveyard.
// Whenever another Insect you control dies, put a +1/+1 counter on Aatchik. Each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AATCHIK_EMERALD_RADIAN,
        "Aatchik, Emerald Radian",
        "{3}{B}{B}{G}",
        &["Insect", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dft", token_ids::INSECT_1_1_GREEN)),
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                ),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When Aatchik enters, create a 1/1 green Insect creature token for each artifact and/or creature card in your graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Insect").other()),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever another Insect you control dies, put a +1/+1 counter on Aatchik. Each opponent loses 1 life."),
    )
}
