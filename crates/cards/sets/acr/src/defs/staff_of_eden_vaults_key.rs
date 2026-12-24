use crate::helpers::*;
use crate::ids::STAFF_OF_EDEN_VAULTS_KEY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Staff of Eden, Vault's Key: When Staff of Eden enters, put target legendary permanent card not named Staff of Eden, Vault's Key from a graveyard onto the battlefield under your control.
// {T}: Draw a card for each permanent you control but don't own.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        STAFF_OF_EDEN_VAULTS_KEY,
        "Staff of Eden, Vault's Key",
        "{6}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .supertype(Supertype::Legendary)
                    .except(ObjectFilter::card_in_graveyard().named("Staff of Eden, Vault's Key")),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When Staff of Eden enters, put target legendary permanent card not named Staff of Eden, Vault's Key from a graveyard onto the battlefield under your control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::permanent()
                        .you_control()
                        .except(ObjectFilter::permanent().you_own()),
                ),
            },
        )
        .with_text("{T}: Draw a card for each permanent you control but don't own."),
    )
}
