use crate::helpers::*;
use crate::ids::EPICENTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Epicenter: Target player sacrifices a land of their choice.
// Threshold — Each player sacrifices all lands they control instead if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(EPICENTER, "Epicenter", "{4}{R}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(
            threshold(),
            Effect::sacrifice_by(Objects::Matching(land()), PlayerRef::EachPlayer),
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: land(),
                count: Amount::Fixed(1),
            },
        ),
    )
}
