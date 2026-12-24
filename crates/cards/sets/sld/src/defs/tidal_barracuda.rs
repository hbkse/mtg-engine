use crate::helpers::*;
use crate::ids::TIDAL_BARRACUDA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tidal Barracuda: Any player may cast spells as though they had flash.
// Your opponents can't cast spells during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_BARRACUDA,
        "Tidal Barracuda",
        "{3}{U}",
        &["Fish"],
        3,
        4,
    )
    // Rules 609.4 / 609.4a: an "as though" permission, applied alongside
    // any other.
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().for_any_player(),
    }))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
