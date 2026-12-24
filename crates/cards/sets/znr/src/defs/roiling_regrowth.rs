use crate::helpers::*;
use crate::ids::ROILING_REGROWTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Roiling Regrowth: Sacrifice a land. Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROILING_REGROWTH, "Roiling Regrowth", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
            search_basic_lands(2, CardDestination::BattlefieldTapped),
        ]),
    )
}
