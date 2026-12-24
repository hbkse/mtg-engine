use crate::helpers::*;
use crate::ids::ZHALFIRIN_DECOY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Zhalfirin Decoy: {T}: Tap target creature. Activate only if you had a creature enter the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHALFIRIN_DECOY,
        "Zhalfirin Decoy",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // However it entered and whether or not it's still there.
            condition: Some(Condition::happened_this_turn(EventFilter::enters(
                creatures_you_control(),
            ))),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("{T}: Tap target creature. Activate only if you had a creature enter the battlefield under your control this turn."),
    )
}
