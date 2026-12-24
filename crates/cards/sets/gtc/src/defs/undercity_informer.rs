use crate::helpers::*;
use crate::ids::UNDERCITY_INFORMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undercity Informer: {1}, Sacrifice a creature: Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_INFORMER,
        "Undercity Informer",
        "{2}{B}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::player()],
            Effect::RevealUntil {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::Graveyard,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            },
        )
        .with_text("{1}, Sacrifice a creature: Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard."),
    )
}
