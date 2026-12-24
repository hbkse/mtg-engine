use crate::helpers::*;
use crate::ids::FEAR_OF_BURNING_ALIVE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Fear of Burning Alive: When this creature enters, it deals 4 damage to each opponent.
// Delirium — Whenever a source you control deals noncombat damage to an opponent, if there are four or more card types among cards in your graveyard, this creature deals that amount of damage to target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_BURNING_ALIVE,
        "Fear of Burning Alive",
        "{4}{R}{R}",
        &["Nightmare"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::when_enters(damage_each_opponent(4))
            .with_text("When this creature enters, it deals 4 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                Some(false),
                DamageRecipient::Player(Who::Opponent),
            ),
            delirium(),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Delirium — Whenever a source you control deals noncombat damage to an opponent, if there are four or more card types among cards in your graveyard, this creature deals that amount of damage to target creature that player controls."),
    )
}
