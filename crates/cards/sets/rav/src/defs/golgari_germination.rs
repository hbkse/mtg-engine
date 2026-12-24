use crate::helpers::*;
use crate::ids::GOLGARI_GERMINATION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golgari Germination: Whenever a nontoken creature you control dies, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOLGARI_GERMINATION, "Golgari Germination", "{1}{B}{G}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().token(false)),
            vec![],
            Effect::create_tokens(token("rav", token_ids::SAPROLING), 1),
        )
        .with_text("Whenever a nontoken creature you control dies, create a 1/1 green Saproling creature token."),
    )
}
