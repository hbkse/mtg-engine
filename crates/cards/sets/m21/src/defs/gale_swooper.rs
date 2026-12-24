use crate::ids::GALE_SWOOPER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gale Swooper: Flying
// When this creature enters, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GALE_SWOOPER, "Gale Swooper", "{3}{W}", &["Griffin"], 3, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text(
                "When this creature enters, target creature gains flying until end of turn.",
            ),
        )
}
