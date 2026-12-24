use crate::helpers::*;
use crate::ids::DIONUS_ELVISH_ARCHDRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dionus, Elvish Archdruid: Elves you control have "Whenever this creature becomes tapped during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once each turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIONUS_ELVISH_ARCHDRUID,
        "Dionus, Elvish Archdruid",
        "{3}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(have(
        ObjectFilter::permanent().subtype("Elf").you_control(),
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::becomes_tapped(ObjectFilter::attached_self())),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Whenever this creature becomes tapped during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once each turn."),
    ))
}
