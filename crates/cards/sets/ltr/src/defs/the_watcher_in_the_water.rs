use crate::helpers::*;
use crate::ids::THE_WATCHER_IN_THE_WATER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Watcher in the Water: The Watcher in the Water enters tapped with nine stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Whenever you draw a card during an opponent's turn, create a 1/1 blue Tentacle creature token.
// Whenever a Tentacle you control dies, untap up to one target Kraken and put a stun counter on up to one target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WATCHER_IN_THE_WATER,
        "The Watcher in the Water",
        "{3}{U}{U}",
        &["Kraken"],
        9,
        9,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: stun(),
        count: Amount::Fixed(9),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::draws(Who::You, None)),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![],
            Effect::create_tokens(token("ltr", token_ids::TENTACLE), 1),
        )
        .with_text("Whenever you draw a card during an opponent's turn, create a 1/1 blue Tentacle creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Tentacle").you_control()),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Kraken")).optional(),
                // Rule 115.3: the second "target" may be the same Kraken.
                TargetSpec::object(nonland_permanent())
                    .optional()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                put_counters(Objects::Target(1), stun(), 1),
            ]),
        )
        .with_text("Whenever a Tentacle you control dies, untap up to one target Kraken and put a stun counter on up to one target nonland permanent."),
    )
}
