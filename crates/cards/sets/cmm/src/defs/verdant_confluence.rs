use crate::helpers::*;
use crate::ids::VERDANT_CONFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Verdant Confluence: Choose three. You may choose the same mode more than once.
// • Put two +1/+1 counters on target creature.
// • Return target permanent card from your graveyard to your hand.
// • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VERDANT_CONFLUENCE, "Verdant Confluence", "{4}{G}{G}").modal_choose(
        3,
        true,
        vec![
            (
                vec![TargetSpec::creature()],
                plus_one(Objects::Target(0), 2),
            ),
            (
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard).you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            ),
        ],
    )
}
