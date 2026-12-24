use crate::ids::SILUMGAR_SORCERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar Sorcerer: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILUMGAR_SORCERER,
        "Silumgar Sorcerer",
        "{1}{U}{U}",
        &["Human", "Wizard", "Sorcerer"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::creature_spell()],
            Effect::counter(0),
        )
        .with_text("When this creature exploits a creature, counter target creature spell."),
    )
}
