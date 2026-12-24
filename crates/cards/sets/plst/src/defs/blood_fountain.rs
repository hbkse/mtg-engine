use crate::helpers::*;
use crate::ids::BLOOD_FOUNTAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blood Fountain: When this artifact enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// {3}{B}, {T}, Sacrifice this artifact: Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOOD_FOUNTAIN, "Blood Fountain", "{B}")
        .with_ability(
            Ability::when_enters(create_blood(Amount::Fixed(1)))
                .with_text("When this artifact enters, create a Blood token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("{3}{B}, {T}, Sacrifice this artifact: Return up to two target creature cards from your graveyard to your hand."),
        )
}
