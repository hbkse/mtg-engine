use crate::ids::WILLBENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Willbender: Morph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, change the target of target spell or ability with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLBENDER, "Willbender", "{1}{U}", &["Human", "Wizard"], 1, 2)
        .with_ability(Ability::morph("{1}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::spell_or_ability_with_single_target()],
                Effect::change_target(0),
            )
            .with_text("When this creature is turned face up, change the target of target spell or ability with a single target."),
        )
}
