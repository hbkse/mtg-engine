use crate::helpers::*;
use crate::ids::NATURES_PANOPLY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Nature's Panoply: Strive — This spell costs {2}{G} more to cast for each target beyond the first.
// Choose any number of target creatures. Put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURES_PANOPLY, "Nature's Panoply", "{G}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{G}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
}
