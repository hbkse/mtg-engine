use crate::helpers::*;
use crate::ids::SUPPER_FOR_SPIDERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Supper for Spiders: Put onto the battlefield under your control all creature cards in your opponents' graveyards that were put there from the battlefield this turn. They are Food artifacts with "{2}, {T}, Sacrifice this artifact: You gain 3 life." (They lose all other types and subtypes.)
pub fn card() -> CardDefinition {
    let cards = || {
        Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::Opponent)
                .put_into_graveyard_from_battlefield_this_turn(),
        )
    };
    let food = Ability::activated(
        vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
        vec![],
        Effect::gain_life(3),
    )
    .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life.");
    CardDefinition::instant(SUPPER_FOR_SPIDERS, "Supper for Spiders", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2e: they're Food artifacts as they enter.
            Effect::EntersWith {
                what: cards(),
                changes: CharacteristicChanges {
                    set_types: Some(vec![CardType::Artifact]),
                    set_subtypes: Some(strings(&["Food"])),
                    add_abilities: vec![food],
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: cards(),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
