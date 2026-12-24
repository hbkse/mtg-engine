use crate::helpers::*;
use crate::ids::SEED_THE_LAND;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Seed the Land: Whenever a land enters, its controller creates a 1/1 green Snake creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEED_THE_LAND, "Seed the Land", "{2}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::ControllerOf(That::Triggering),
                token("sok", token_ids::SNAKE_1_1_GREEN),
                Amount::Fixed(1),
            ),
        )
        .with_text(
            "Whenever a land enters, its controller creates a 1/1 green Snake creature token.",
        ),
    )
}
