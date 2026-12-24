use crate::ids::SIREN_OF_THE_FANGED_COAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Siren of the Fanged Coast: Flying
// Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, gain control of target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIREN_OF_THE_FANGED_COAST,
        "Siren of the Fanged Coast",
        "{3}{U}{U}",
        &["Siren"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::tribute(3))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text(
            "When this creature enters, if tribute wasn't paid, gain control of target creature.",
        ),
    )
}
