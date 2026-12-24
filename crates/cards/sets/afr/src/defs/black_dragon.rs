use crate::helpers::opponents_creature;
use crate::ids::BLACK_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Black Dragon: Flying
// Acid Breath — When this creature enters, target creature an opponent controls gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLACK_DRAGON, "Black Dragon", "{5}{B}{B}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::pump(0, -3, -3),
            )
            .with_text("Acid Breath — When this creature enters, target creature an opponent controls gets -3/-3 until end of turn."),
        )
}
