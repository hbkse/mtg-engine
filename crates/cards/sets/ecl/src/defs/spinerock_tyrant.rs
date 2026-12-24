use crate::helpers::*;
use crate::ids::SPINEROCK_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Spinerock Tyrant: Flying
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever you cast an instant or sorcery spell with a single target, you may copy it. If you do, those spells gain wither. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINEROCK_TYRANT,
        "Spinerock Tyrant",
        "{3}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Flying, Wither])
    .with_ability(
        // Rule 115.7b: "with a single target". The copy (707.10c: new targets
        // may be chosen) is the object last created.
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell().with_single_target()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::copy_spell(Objects::Triggering).named("copied"),
                    Effect::gain_keyword(Objects::Triggering, Wither),
                    Effect::gain_keyword(Objects::named("copied"), Wither),
                ])),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell with a single target, you may copy it. If you do, those spells gain wither. You may choose new targets for the copy."),
    )
}
