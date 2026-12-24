use crate::helpers::*;
use crate::ids::FAN_FAVORITE;
use mtg_engine_core::ability::{Ability, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fan Favorite: Assist (Another player can pay up to {3} of this spell's cost.)
// {2}: This creature gets +1/+1 until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAN_FAVORITE,
        "Fan Favorite",
        "{3}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::assist())
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump(Objects::This, 1, 1))
            .activated_by(Activator::AnyPlayer)
            .with_text("{2}: This creature gets +1/+1 until end of turn. Any player may activate this ability."),
    )
}
