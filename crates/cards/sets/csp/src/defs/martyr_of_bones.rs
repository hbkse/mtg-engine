use crate::helpers::*;
use crate::ids::MARTYR_OF_BONES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Martyr of Bones: {1}, Reveal X black cards from your hand, Sacrifice this creature: Exile up to X target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTYR_OF_BONES, "Martyr of Bones", "{B}", &["Human", "Wizard"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    // Rule 107.3a: X is the number of cards revealed.
                    Cost::reveal_x_cards(ObjectFilter::card_in_hand().you_own().color(Color::Black)),
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .up_to(Amount::X)
                    .together(Together::SameOwner)],
                Effect::exile(Objects::EachTarget),
            )
            .with_text("{1}, Reveal X black cards from your hand, Sacrifice this creature: Exile up to X target cards from a single graveyard."),
        )
}
