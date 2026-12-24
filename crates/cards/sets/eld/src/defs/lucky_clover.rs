use crate::helpers::*;
use crate::ids::LUCKY_CLOVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lucky Clover: Whenever you cast an Adventure instant or sorcery spell, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUCKY_CLOVER, "Lucky Clover", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell().subtype("Adventure")),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast an Adventure instant or sorcery spell, copy it. You may choose new targets for the copy."),
    )
}
