use crate::helpers::*;
use crate::ids::THE_FANTASTIC_FOUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Fantastic Four: When The Fantastic Four enter and whenever you cast a spell with power, toughness, or mana value 4, choose one that hasn't been chosen this turn.
// • Create a 0/4 colorless Wall creature token with defender.
// • The Fantastic Four deal 3 damage to each opponent.
// • Put two +1/+1 counters on target creature.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FANTASTIC_FOUR,
        "The Fantastic Four",
        "{R}{G}{W}{U}",
        &["Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 208.3: a spell has power and toughness only if it's a creature
        // or has them printed on it (a Vehicle).
        Ability::triggered_modal(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().min_power(4).max_power(4),
                    ObjectFilter::spell().min_toughness(4).max_toughness(4),
                    ObjectFilter::spell().mana_value(4),
                ])),
            ]),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("msc", token_ids::WALL_0_4_COLORLESS_DEFENDER), 1),
                ),
                (vec![], damage_each_opponent(3)),
                (
                    vec![TargetSpec::creature()],
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                ),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("When The Fantastic Four enter and whenever you cast a spell with power, toughness, or mana value 4, choose one that hasn't been chosen this turn."),
    )
}
