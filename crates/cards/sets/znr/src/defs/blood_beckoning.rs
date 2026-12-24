use crate::helpers::*;
use crate::ids::BLOOD_BECKONING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blood Beckoning: Kicker {3}
// Return target creature card from your graveyard to your hand. If this spell was kicked, instead return two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_BECKONING, "Blood Beckoning", "{B}")
        .with_ability(Ability::kicker("{3}"))
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()).unless_kicked(),
                TargetSpec::object(creature_card_in_your_graveyard())
                    .exactly(Amount::Fixed(2))
                    .if_kicked(),
            ],
            // Only the specs that apply have targets: one unkicked, two kicked.
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
