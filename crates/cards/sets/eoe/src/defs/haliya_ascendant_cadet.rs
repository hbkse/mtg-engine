use crate::helpers::*;
use crate::ids::HALIYA_ASCENDANT_CADET;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Haliya, Ascendant Cadet: Whenever Haliya enters or attacks, put a +1/+1 counter on target creature you control.
// Whenever one or more creatures you control with +1/+1 counters on them deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALIYA_ASCENDANT_CADET,
        "Haliya, Ascendant Cadet",
        "{2}{G}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text(
            "Whenever Haliya enters or attacks, put a +1/+1 counter on target creature you control.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true)).source(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control with +1/+1 counters on them deal combat damage to a player, draw a card."),
    )
}
