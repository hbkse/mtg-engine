use crate::ids::ATARKA_EFREET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Atarka Efreet: Megamorph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATARKA_EFREET,
        "Atarka Efreet",
        "{3}{R}",
        &["Efreet", "Shaman"],
        5,
        1,
    )
    .with_ability(Ability::megamorph("{2}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature is turned face up, it deals 1 damage to any target."),
    )
}
