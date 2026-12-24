use crate::helpers::*;
use crate::ids::STIRRING_HOPESINGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Stirring Hopesinger: Flying, lifelink
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STIRRING_HOPESINGER, "Stirring Hopesinger", "{2}{W}", &["Bird", "Bard"], 1, 3)
        .with_keywords(&[Flying, Lifelink])
        .with_ability(
            Ability::triggered(
                repartee(),
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
            )
            .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on each creature you control."),
        )
}
