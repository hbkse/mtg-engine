use crate::ids::BRIARPACK_ALPHA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Briarpack Alpha: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARPACK_ALPHA,
        "Briarpack Alpha",
        "{3}{G}",
        &["Wolf"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("When this creature enters, target creature gets +2/+2 until end of turn."),
    )
}
