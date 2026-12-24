use crate::helpers::*;
use crate::ids::TERRAIN_GENERATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Terrain Generator: {T}: Add {C}.
// {2}, {T}: You may put a basic land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(TERRAIN_GENERATOR, "Terrain Generator")
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{2}, {T}: You may put a basic land card from your hand onto the battlefield tapped."),
    )
}
