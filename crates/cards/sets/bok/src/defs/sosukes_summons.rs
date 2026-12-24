use crate::helpers::*;
use crate::ids::SOSUKES_SUMMONS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sosuke's Summons: Create two 1/1 green Snake creature tokens.
// Whenever a nontoken Snake you control enters, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOSUKES_SUMMONS, "Sosuke's Summons", "{2}{G}")
.spell(vec![], Effect::create_tokens(token("bok", token_ids::SNAKE_1_1_GREEN), 2))
.with_ability(Ability::triggered_from_graveyard(Trigger::enters(ObjectFilter::permanent().subtype("Snake").you_control().token(false)), None, vec![], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::This)) }).with_text("Whenever a nontoken Snake you control enters, you may return this card from your graveyard to your hand."))
}
