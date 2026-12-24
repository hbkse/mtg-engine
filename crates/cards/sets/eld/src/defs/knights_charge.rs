use crate::helpers::*;
use crate::ids::KNIGHTS_CHARGE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Knights' Charge: Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life.
// {6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KNIGHTS_CHARGE, "Knights' Charge", "{1}{W}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().subtype("Knight")),
                vec![],
                drain(1),
            )
            .with_text("Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}{W}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Creature)
                            .subtype("Knight"),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("{6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from your graveyard to the battlefield."),
        )
}
