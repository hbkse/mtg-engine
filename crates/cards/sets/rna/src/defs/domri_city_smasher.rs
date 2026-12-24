use crate::helpers::*;
use crate::ids::DOMRI_CITY_SMASHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Domri, City Smasher: +2: Creatures you control get +1/+1 and gain haste until end of turn.
// −3: Domri deals 3 damage to any target.
// −8: Put three +1/+1 counters on each creature you control. Those creatures gain trample until end of turn.
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::planeswalker(DOMRI_CITY_SMASHER, "Domri, City Smasher", "{4}{R}{G}", "Domri", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: mine(),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(mine(), Keyword::Haste),
                ]),
            )
            .with_text("+2: Creatures you control get +1/+1 and gain haste until end of turn."),
        )
        .with_ability(
            Ability::loyalty(-3, vec![TargetSpec::any_target()], Effect::damage(3, 0))
                .with_text("−3: Domri deals 3 damage to any target."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: mine(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(3),
                    },
                    Effect::gain_keyword(mine(), Keyword::Trample),
                ]),
            )
            .with_text("−8: Put three +1/+1 counters on each creature you control. Those creatures gain trample until end of turn."),
        )
}
