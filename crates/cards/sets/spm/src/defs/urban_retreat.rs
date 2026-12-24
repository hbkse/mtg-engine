use crate::helpers::*;
use crate::ids::URBAN_RETREAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Urban Retreat: This land enters tapped.
// {T}: Add {G}, {W}, or {U}.
// {2}, Return a tapped creature you control to its owner's hand: Put this card from your hand onto the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(URBAN_RETREAT, "Urban Retreat")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::White,
            ManaType::Blue,
        ]))
        .with_ability(
            // Rule 113.6m: the effect moves this card from the hand, so the
            // ability works only there.
            Ability::activated_sorcery(
                vec![
                    Cost::Mana(cost("{2}")),
                    Cost::return_permanent(creatures_you_control().tapped(true)),
                ],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(ObjectFilter::this_card_in_hand()),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("{2}, Return a tapped creature you control to its owner's hand: Put this card from your hand onto the battlefield. Activate only as a sorcery."),
        )
}
