use crate::helpers::*;
use crate::ids::SRAMS_EXPERTISE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sram's Expertise: Create three 1/1 colorless Servo artifact creature tokens.
// You may cast a spell with mana value 3 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SRAMS_EXPERTISE, "Sram's Expertise", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("aer", token_ids::SERVO), 3),
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Fixed(3)),
        ]),
    )
}
