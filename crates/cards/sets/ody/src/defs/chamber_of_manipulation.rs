use crate::helpers::*;
use crate::ids::CHAMBER_OF_MANIPULATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chamber of Manipulation: Enchant land
// Enchanted land has "{T}, Discard a card: Gain control of target creature until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHAMBER_OF_MANIPULATION,
        "Chamber of Manipulation",
        "{2}{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(attached_has(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
        )
        .with_text("{T}, Discard a card: Gain control of target creature until end of turn."),
    ))
}
