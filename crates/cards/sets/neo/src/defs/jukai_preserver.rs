use crate::helpers::*;
use crate::ids::JUKAI_PRESERVER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Jukai Preserver: When this creature enters, put a +1/+1 counter on target creature you control.
// Channel — {2}{G}, Discard this card: Put a +1/+1 counter on each of up to two target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUKAI_PRESERVER,
        "Jukai Preserver",
        "{3}{G}",
        &["Human", "Druid"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("Channel — {2}{G}, Discard this card: Put a +1/+1 counter on each of up to two target creatures you control."),
    )
}
