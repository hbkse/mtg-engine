use crate::ids::WELKIN_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Welkin Guide: Flying
// When this creature enters, target creature gets +2/+2 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WELKIN_GUIDE, "Welkin Guide", "{4}{W}", &["Bird", "Cleric"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ]),
            )
            .with_text("When this creature enters, target creature gets +2/+2 and gains flying until end of turn."),
        )
}
