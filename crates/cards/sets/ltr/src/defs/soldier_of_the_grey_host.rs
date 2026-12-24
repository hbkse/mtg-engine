use crate::helpers::*;
use crate::ids::SOLDIER_OF_THE_GREY_HOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soldier of the Grey Host: Flash
// Flying
// When this creature enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDIER_OF_THE_GREY_HOST,
        "Soldier of the Grey Host",
        "{3}{W}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters, target creature gets +2/+0 until end of turn."),
    )
}
