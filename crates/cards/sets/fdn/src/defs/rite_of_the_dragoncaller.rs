use crate::helpers::*;
use crate::ids::RITE_OF_THE_DRAGONCALLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rite of the Dragoncaller: Whenever you cast an instant or sorcery spell, create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        RITE_OF_THE_DRAGONCALLER,
        "Rite of the Dragoncaller",
        "{4}{R}{R}",
    )
    .with_ability(Ability::triggered(
        Trigger::you_cast(instant_or_sorcery_spell()),
        vec![],
        Effect::create_tokens(token("fdn", token_ids::DRAGON_5_5_RED), 1),
    ).with_text("Whenever you cast an instant or sorcery spell, create a 5/5 red Dragon creature token with flying."))
}
