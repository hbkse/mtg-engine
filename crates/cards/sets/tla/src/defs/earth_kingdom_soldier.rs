use crate::helpers::plus_one_counter_on;
use crate::ids::EARTH_KINGDOM_SOLDIER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Earth Kingdom Soldier: Vigilance
// When this creature enters, put a +1/+1 counter on each of up to two target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_KINGDOM_SOLDIER,
        "Earth Kingdom Soldier",
        "{4}{G/W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("When this creature enters, put a +1/+1 counter on each of up to two target creatures you control."),
    )
}
