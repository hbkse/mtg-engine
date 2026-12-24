use crate::ids::OFFENDER_AT_LARGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Offender at Large: Disguise {4}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature enters or is turned face up, up to one target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OFFENDER_AT_LARGE,
        "Offender at Large",
        "{4}{R}",
        &["Giant", "Rogue"],
        5,
        4,
    )
    .with_ability(Ability::disguise("{4}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![TargetSpec::creature().optional()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters or is turned face up, up to one target creature gets +2/+0 until end of turn."),
    )
}
