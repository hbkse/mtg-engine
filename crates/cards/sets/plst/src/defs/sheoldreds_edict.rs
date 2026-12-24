use crate::helpers::*;
use crate::ids::SHEOLDREDS_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sheoldred's Edict: Choose one —
// • Each opponent sacrifices a nontoken creature of their choice.
// • Each opponent sacrifices a creature token of their choice.
// • Each opponent sacrifices a planeswalker of their choice.
pub fn card() -> CardDefinition {
    let sacrifice = |filter: ObjectFilter| {
        (
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::instant(SHEOLDREDS_EDICT, "Sheoldred's Edict", "{1}{B}").modal(vec![
        sacrifice(ObjectFilter::creature().token(false)),
        sacrifice(ObjectFilter::creature().token(true)),
        sacrifice(planeswalker()),
    ])
}
