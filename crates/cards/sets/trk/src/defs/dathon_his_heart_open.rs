use crate::helpers::*;
use crate::ids::DATHON_HIS_HEART_OPEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dathon, His Heart Open: Whenever you cast an enchantment spell, draw a card. If it's a Saga spell, Dathon deals 2 damage to each opponent.
// {2}: Choose a counter on target enchantment you control. Put another counter of that kind on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DATHON_HIS_HEART_OPEN,
        "Dathon, His Heart Open",
        "{G}{U}{R}",
        &["Tamarian", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::spell().subtype("Saga"),
                    },
                    damage_each_opponent(2),
                ),
            ]),
        )
        .with_text("Whenever you cast an enchantment spell, draw a card. If it's a Saga spell, Dathon deals 2 damage to each opponent."),
    )
    .with_ability(
        activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )],
            Effect::another_counter_of_chosen_kind(0),
            true,
            false,
            None,
        )
        .with_text("{2}: Choose a counter on target enchantment you control. Put another counter of that kind on it. Activate only as a sorcery."),
    )
}
