use crate::helpers::*;
use crate::ids::AGATHAS_CHAMPION;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Agatha's Champion: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Trample
// When this creature enters, if it was bargained, it fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGATHAS_CHAMPION,
        "Agatha's Champion",
        "{4}{G}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::bargain())
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("When this creature enters, if it was bargained, it fights up to one target creature you don't control."),
    )
}
