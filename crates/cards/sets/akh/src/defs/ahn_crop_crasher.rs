use crate::ids::AHN_CROP_CRASHER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;
// Haste (This creature can attack and {T} as soon as it comes under your control.)
// You may exert this creature as it attacks. When you do, target creature can't block this turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AHN_CROP_CRASHER,
        "Ahn-Crop Crasher",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When you do, target creature can't block this turn."),
    )
}
