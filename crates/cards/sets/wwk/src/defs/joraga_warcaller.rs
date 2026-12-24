use crate::helpers::*;
use crate::ids::JORAGA_WARCALLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Joraga Warcaller: Multikicker {1}{G} (You may pay an additional {1}{G} any number of times as you cast this spell.)
// This creature enters with a +1/+1 counter on it for each time it was kicked.
// Other Elf creatures you control get +1/+1 for each +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let per_counter = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        JORAGA_WARCALLER,
        "Joraga Warcaller",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::multikicker("{1}{G}"))
    .with_ability(enters_with_plus_one_counter_per_kick())
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature()
            .you_control()
            .subtype("Elf")
            .other(),
        power: per_counter(),
        toughness: per_counter(),
    }))
}
