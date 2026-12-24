use crate::helpers::*;
use crate::ids::GENESIS_CHAMBER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Genesis Chamber: Whenever a nontoken creature enters, if this artifact is untapped, that creature's controller creates a 1/1 colorless Myr artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GENESIS_CHAMBER, "Genesis Chamber", "{2}")
.with_ability(Ability::triggered_if(Trigger::enters(ObjectFilter::creature().token(false)), this_is_untapped(), vec![], Effect::create_tokens_for(PlayerRef::ControllerOf(That::Triggering), token("dst", token_ids::MYR_1_1_COLORLESS), Amount::Fixed(1))).with_text("Whenever a nontoken creature enters, if this artifact is untapped, that creature's controller creates a 1/1 colorless Myr artifact creature token."))
}
