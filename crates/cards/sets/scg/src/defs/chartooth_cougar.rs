use crate::helpers::*;
use crate::ids::CHARTOOTH_COUGAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Chartooth Cougar: {R}: This creature gets +1/+0 until end of turn.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARTOOTH_COUGAR,
        "Chartooth Cougar",
        "{5}{R}",
        &["Cat", "Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
