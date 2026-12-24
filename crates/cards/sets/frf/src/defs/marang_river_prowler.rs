use crate::helpers::*;
use crate::ids::MARANG_RIVER_PROWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Marang River Prowler: This creature can't block and can't be blocked.
// You may cast this card from your graveyard as long as you control a black or green permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARANG_RIVER_PROWLER,
        "Marang River Prowler",
        "{2}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::CastFromGraveyardIf(you_control_one(
        ObjectFilter::permanent()
            .color(Color::Black)
            .color(Color::Green),
    )))
}
