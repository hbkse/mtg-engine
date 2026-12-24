use crate::helpers::*;
use crate::ids::CHAMPION_OF_DUSAN;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Champion of Dusan: Trample
// Renew — {1}{G}, Exile this card from your graveyard: Put a +1/+1 counter and a trample counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_DUSAN,
        "Champion of Dusan",
        "{2}{G}",
        &["Human", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(renew(
        "{1}{G}",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            put_counters(Objects::Target(0), named("trample"), 1),
        ]),
        "Renew — {1}{G}, Exile this card from your graveyard: Put a +1/+1 counter and a trample counter on target creature. Activate only as a sorcery.",
    ))
}
