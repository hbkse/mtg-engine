use crate::helpers::*;
use crate::ids::GLEN_ELENDRA_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glen Elendra Guardian: Flash
// Flying
// This creature enters with a -1/-1 counter on it.
// {1}{U}, Remove a counter from this creature: Counter target noncreature spell. Its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEN_ELENDRA_GUARDIAN,
        "Glen Elendra Guardian",
        "{2}{U}",
        &["Faerie", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{U}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![TargetSpec::noncreature_spell()],
            // The draw first, while the spell's controller is still found
            // through the target (nothing happens between the two).
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(1),
                },
                Effect::counter(0),
            ]),
        )
        .with_text("{1}{U}, Remove a counter from this creature: Counter target noncreature spell. Its controller draws a card."),
    )
}
