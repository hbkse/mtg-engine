use crate::ids::GALUFS_FINAL_ACT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Galuf's Final Act: Until end of turn, target creature gets +1/+0 and gains "When this creature dies, put a number of +1/+1 counters equal to its power on up to one target creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALUFS_FINAL_ACT, "Galuf's Final Act", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_dies(),
                    vec![TargetSpec::creature().optional()],
                    // Rule 608.2h: its power as it last existed.
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                )
                .with_text("When this creature dies, put a number of +1/+1 counters equal to its power on up to one target creature."),
            ),
        ]),
    )
}
