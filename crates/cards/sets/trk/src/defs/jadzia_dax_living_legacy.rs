use crate::helpers::*;
use crate::ids::JADZIA_DAX_LIVING_LEGACY;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Jadzia Dax, Living Legacy: At the beginning of your first main phase, put a +1/+1 counter on Jadzia Dax, then add an amount of {G} equal to the number of counters on her.
// Transfer Symbiont — {2}{G}, Discard this card: Put two +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADZIA_DAX_LIVING_LEGACY,
        "Jadzia Dax, Living Legacy",
        "{1}{G}",
        &["Trill", "Scientist"],
        0,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Green],
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TotalCounters,
                    },
                }),
            ]),
        )
        .with_text("At the beginning of your first main phase, put a +1/+1 counter on Jadzia Dax, then add an amount of {G} equal to the number of counters on her."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            put_counters(
                Objects::Target(0),
                mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                2,
            ),
        )
        .with_text("Transfer Symbiont — {2}{G}, Discard this card: Put two +1/+1 counters on target creature."),
    )
}
