use crate::helpers::*;
use crate::ids::ULVENWALD_TRACKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ulvenwald Tracker: {1}{G}, {T}: Target creature you control fights another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULVENWALD_TRACKER,
        "Ulvenwald Tracker",
        "{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("{1}{G}, {T}: Target creature you control fights another target creature."),
    )
}
