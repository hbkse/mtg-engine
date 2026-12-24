use crate::helpers::*;
use crate::ids::PERRIE_THE_PULVERIZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Perrie, the Pulverizer: When Perrie enters, put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of turn, where X is the number of different kinds of counters among permanents you control.
pub fn card() -> CardDefinition {
    let kinds = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::DistinctCounterKinds,
    };
    CardDefinition::creature(PERRIE_THE_PULVERIZER, "Perrie, the Pulverizer", "{1}{G}{W}{U}", &["Rhino", "Soldier"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::shield(), 1),
            )
            .with_text("When Perrie enters, put a shield counter on target creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: kinds(),
                        toughness: kinds(),
                    },
                ]),
            )
            .with_text("Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of turn, where X is the number of different kinds of counters among permanents you control."),
        )
}
