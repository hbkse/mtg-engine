use crate::helpers::*;
use crate::ids::PLANAR_ENGINEERING;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Planar Engineering: Sacrifice two lands. Search your library for four basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANAR_ENGINEERING, "Planar Engineering", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(Land),
                count: Amount::Fixed(2),
            },
            search_basic_lands(4, CardDestination::BattlefieldTapped),
        ]),
    )
}
