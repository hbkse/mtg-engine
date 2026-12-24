use crate::helpers::*;
use crate::ids::ALESHA_WHO_LAUGHS_AT_FATE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Alesha, Who Laughs at Fate: First strike. Whenever Alesha attacks, put a +1/+1 counter on it. Raid — At the beginning of your end step, if you attacked this turn, return target creature card with mana value less than or equal to Alesha's power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALESHA_WHO_LAUGHS_AT_FATE,
        "Alesha, Who Laughs at Fate",
        "{1}{B}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::when_attacks(Effect::plus_one_counters_on_self(1)).with_text("Whenever Alesha attacks, put a +1/+1 counter on it."))
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::you_attacked_this_turn(),
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value_amount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    ).with_text("Raid — At the beginning of your end step, if you attacked this turn, return target creature card with mana value less than or equal to Alesha's power from your graveyard to the battlefield."))
}
