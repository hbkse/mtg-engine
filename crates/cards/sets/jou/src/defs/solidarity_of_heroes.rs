use crate::helpers::*;
use crate::ids::SOLIDARITY_OF_HEROES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Solidarity of Heroes: Strive — This spell costs {1}{G} more to cast for each target beyond the first.
// Choose any number of target creatures. Double the number of +1/+1 counters on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLIDARITY_OF_HEROES, "Solidarity of Heroes", "{1}{G}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{G}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::DoubleCounters {
                on: Objects::EachTarget,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
}
