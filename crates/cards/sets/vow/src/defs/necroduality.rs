use crate::helpers::*;
use crate::ids::NECRODUALITY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Necroduality: Whenever a nontoken Zombie you control enters, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECRODUALITY, "Necroduality", "{3}{U}").with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Zombie")
                    .token(false)
                    .you_control(),
            ),
            vec![],
            token_copy(Objects::Triggering, CopyExceptions::default()),
        )
        .with_text("Whenever a nontoken Zombie you control enters, create a token that's a copy of that creature."),
    )
}
