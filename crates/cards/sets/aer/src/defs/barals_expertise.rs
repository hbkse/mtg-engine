use crate::helpers::*;
use crate::ids::BARALS_EXPERTISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baral's Expertise: Return up to three target artifacts and/or creatures to their owners' hands.
// You may cast a spell with mana value 4 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARALS_EXPERTISE, "Baral's Expertise", "{3}{U}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature()).up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Fixed(4)),
        ]),
    )
}
