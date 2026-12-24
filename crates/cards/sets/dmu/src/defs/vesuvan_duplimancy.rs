use crate::helpers::*;
use crate::ids::VESUVAN_DUPLIMANCY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Vesuvan Duplimancy: Whenever you cast a spell that targets only a single artifact or creature you control, create a token that's a copy of that artifact or creature, except it's not legendary.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESUVAN_DUPLIMANCY, "Vesuvan Duplimancy", "{3}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .targets_only(artifact_or_creature().you_control()),
            ),
            vec![],
            // The one artifact or
            // creature the spell targeted as it was cast is copied (603.10a, 115.7;
            // 608.2h: as it last existed if it has left the battlefield).
            token_copy(
                Objects::TargetsOf(Box::new(Objects::Triggering)),
                CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
            ),
        )
        .with_text("Whenever you cast a spell that targets only a single artifact or creature you control, create a token that's a copy of that artifact or creature, except it's not legendary."),
    )
}
