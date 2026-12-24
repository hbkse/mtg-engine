use crate::helpers::*;
use crate::ids::HERMIT_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Hermit Druid: {G}, {T}: Reveal cards from the top of your library until you reveal a basic land card. Put that card into your hand and all other cards revealed this way into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERMIT_DRUID,
        "Hermit Druid",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            },
        )
        .with_text("{G}, {T}: Reveal cards from the top of your library until you reveal a basic land card. Put that card into your hand and all other cards revealed this way into your graveyard."),
    )
}
