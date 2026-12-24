use crate::helpers::*;
use crate::ids::MERCILESS_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
// {2}{B}, Discard a card: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCILESS_ETERNAL,
        "Merciless Eternal",
        "{2}{B}",
        &["Zombie", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::afflict(2))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::DiscardCard],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{2}{B}, Discard a card: This creature gets +2/+2 until end of turn."),
    )
}
