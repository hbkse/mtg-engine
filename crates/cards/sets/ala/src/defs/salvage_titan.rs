use crate::helpers::*;
use crate::ids::SALVAGE_TITAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Salvage Titan: You may sacrifice three artifacts rather than pay this spell's mana cost.
// Exile three artifact cards from your graveyard: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let sacrifice =
        || Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact));
    let exile = || {
        Cost::ExileMatching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
        )
    };
    CardDefinition::creature(SALVAGE_TITAN, "Salvage Titan", "{4}{B}{B}", &["Golem"], 6, 4)
        .also_type(CardType::Artifact)
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![sacrifice(), sacrifice(), sacrifice()],
            spend_only_mana_from: None,
        })
        .with_ability(graveyard_ability(
            vec![exile(), exile(), exile()],
            // Rule 400.7j lets the effect find the card its cost exiled,
            // but "from your graveyard" names where it's returned from:
            // exiled to pay the cost, it isn't returned (ruling).
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_graveyard().this())),
            None,
            "Exile three artifact cards from your graveyard: Return this card from your graveyard to your hand.",
        ))
}
