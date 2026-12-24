use crate::helpers::*;
use crate::ids::UNDEAD_LEOTAU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Undead Leotau: {R}: This creature gets +1/-1 until end of turn.
// Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_LEOTAU,
        "Undead Leotau",
        "{5}{B}",
        &["Zombie", "Cat"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(Ability::unearth("{2}{B}"))
}
