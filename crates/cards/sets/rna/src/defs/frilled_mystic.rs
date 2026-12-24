use crate::ids::FRILLED_MYSTIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Frilled Mystic: Flash
// When this creature enters, you may counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_MYSTIC,
        "Frilled Mystic",
        "{G}{G}{U}{U}",
        &["Elf", "Lizard", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::spell()],
            Effect::Optional {
                effect: Box::new(Effect::counter(0)),
            },
        )
        .with_text("When this creature enters, you may counter target spell."),
    )
}
