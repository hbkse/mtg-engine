use crate::ids::BOGARDAN_RAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bogardan Rager: Flash
// When this creature enters, target creature gets +4/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_RAGER,
        "Bogardan Rager",
        "{5}{R}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 4, 0),
        )
        .with_text("When this creature enters, target creature gets +4/+0 until end of turn."),
    )
}
