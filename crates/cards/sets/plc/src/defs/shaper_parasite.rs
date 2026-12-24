use crate::ids::SHAPER_PARASITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shaper Parasite: Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gets +2/-2 or -2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAPER_PARASITE,
        "Shaper Parasite",
        "{1}{U}{U}",
        &["Illusion"],
        2,
        3,
    )
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::creature()],
            Effect::ChoiceOf(vec![Effect::pump(0, 2, -2), Effect::pump(0, -2, 2)]),
        )
        .with_text("When this creature is turned face up, target creature gets +2/-2 or -2/+2 until end of turn."),
    )
}
