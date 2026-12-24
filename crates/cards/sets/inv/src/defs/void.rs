use crate::ids::VOID;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Void: Choose a number. Destroy all artifacts and creatures with mana value equal to that number. Then target player reveals their hand and discards all nonland cards with mana value equal to the number.
pub fn card() -> CardDefinition {
    let their_hand = || {
        ObjectFilter::card_in_hand()
            .owned_by(ControllerFilter::TargetPlayer(0))
            .not_type(CardType::Land)
            .mana_value_amount(Amount::ChosenNumber)
    };
    CardDefinition::sorcery(VOID, "Void", "{3}{B}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseNumber { min: 0, max: None },
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::ChosenNumber),
            )),
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
            Effect::DiscardObjects(Objects::Matching(their_hand())),
        ]),
    )
}
