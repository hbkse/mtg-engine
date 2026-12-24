use crate::helpers::*;
use crate::ids::THE_FLESH_IS_WEAK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Flesh Is Weak: When this enchantment enters, put a +1/+1 counter on each creature you control.
// Creatures you control with +1/+1 counters on them are artifacts in addition to their other types.
// Nonartifact creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_FLESH_IS_WEAK, "The Flesh Is Weak", "{2}{W}{U}{B}")
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ))
            .with_text(
                "When this enchantment enters, put a +1/+1 counter on each creature you control.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        }))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().not_type(CardType::Artifact),
            -1,
            -1,
        ))
}
