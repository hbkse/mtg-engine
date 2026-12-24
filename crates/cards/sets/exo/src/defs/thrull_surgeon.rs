use crate::helpers::*;
use crate::ids::THRULL_SURGEON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thrull Surgeon: {1}{B}, Sacrifice this creature: Look at target player's hand and choose a card from it. That player discards that card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRULL_SURGEON,
        "Thrull Surgeon",
        "{1}{B}",
        &["Thrull"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}{B}, Sacrifice this creature: Look at target player's hand and choose a card from it. That player discards that card. Activate only as a sorcery."),
    )
}
