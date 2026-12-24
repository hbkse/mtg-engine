use crate::helpers::*;
use crate::ids::ENTISH_RESTORATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Entish Restoration: Sacrifice a land. Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle. If you control a creature with power 4 or greater, instead search your library for up to three basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENTISH_RESTORATION, "Entish Restoration", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
            // Checked after the sacrifice (608.2c).
            Effect::if_else(
                ferocious(),
                search_basic_lands(3, CardDestination::BattlefieldTapped),
                search_basic_lands(2, CardDestination::BattlefieldTapped),
            ),
        ]),
    )
}
