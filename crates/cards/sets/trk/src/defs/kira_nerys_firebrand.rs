use crate::helpers::*;
use crate::ids::KIRA_NERYS_FIREBRAND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kira Nerys, Firebrand: Trample
// If a creature you control would enter while you control an attacking creature, instead it enters tapped and attacking.
// Whenever another creature you control enters, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIRA_NERYS_FIREBRAND,
        "Kira Nerys, Firebrand",
        "{1}{R}{W}",
        &["Bajoran", "Soldier"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    // Rules 614.1c / 508.4: a replacement effect while the condition holds.
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::creature().attacking(), 1),
        StaticAbility::EntersTappedAndAttacking {
            filter: ObjectFilter::creature().you_control(),
        },
    ))
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::pump(Objects::Triggering, 1, 1),
        )
        .with_text(
            "Whenever another creature you control enters, it gets +1/+1 until end of turn.",
        ),
    )
}
