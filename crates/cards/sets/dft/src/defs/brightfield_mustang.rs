use crate::ids::BRIGHTFIELD_MUSTANG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brightfield Mustang: Whenever this creature attacks while saddled, untap it and put a +1/+1 counter on it.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTFIELD_MUSTANG,
        "Brightfield Mustang",
        "{3}{W}",
        &["Horse", "Mount"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text(
            "Whenever this creature attacks while saddled, untap it and put a +1/+1 counter on it.",
        ),
    )
    .with_ability(Ability::saddle(1))
}
