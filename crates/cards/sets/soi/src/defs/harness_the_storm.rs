use crate::helpers::*;
use crate::ids::HARNESS_THE_STORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harness the Storm: Whenever you cast an instant or sorcery spell from your hand, you may cast target card with the same name as that spell from your graveyard. (You still pay its costs.)
pub fn card() -> CardDefinition {
    // Target 1.
    CardDefinition::enchantment(HARNESS_THE_STORM, "Harness the Storm", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell().cast_from_hand()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().same_name_as(Objects::Triggering),
            )],
            Effect::may_cast(Objects::Target(0), false),
        )
        .with_text("Whenever you cast an instant or sorcery spell from your hand, you may cast target card with the same name as that spell from your graveyard."),
    )
}
