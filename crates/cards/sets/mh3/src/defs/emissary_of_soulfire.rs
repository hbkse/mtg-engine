use crate::ids::EMISSARY_OF_SOULFIRE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Emissary of Soulfire: When this creature enters, you get {E}{E}{E} (three energy counters).
// Pay {E}{E}: Put an exalted counter on target creature you control. Activate only as a sorcery. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMISSARY_OF_SOULFIRE,
        "Emissary of Soulfire",
        "{1}{W}{U}",
        &["Djinn", "Monk"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::energy(PlayerRef::Controller, 3),
        )
        .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(2)],
            vec![TargetSpec::creature().you_control()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::Named("exalted".into()),
                count: Amount::Fixed(1),
            },
        )
        .activate_only_as_sorcery()
        .with_text("Pay {E}{E}: Put an exalted counter on target creature you control. Activate only as a sorcery."),
    )
}
