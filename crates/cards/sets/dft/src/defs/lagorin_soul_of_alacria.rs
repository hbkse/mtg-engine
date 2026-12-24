use crate::helpers::*;
use crate::ids::LAGORIN_SOUL_OF_ALACRIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lagorin, Soul of Alacria: Flying
// Whenever Lagorin attacks while saddled, put a +1/+1 counter on each of up to two target Mounts and/or Vehicles.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAGORIN_SOUL_OF_ALACRIA,
        "Lagorin, Soul of Alacria",
        "{G}{W}",
        &["Beast", "Mount"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![TargetSpec::object(mount_or_vehicle()).up_to(Amount::Fixed(2))],
            plus_one_counter(Objects::EachTarget),
        )
        .with_text("Whenever Lagorin attacks while saddled, put a +1/+1 counter on each of up to two target Mounts and/or Vehicles."),
    )
    .with_ability(Ability::saddle(1))
}
