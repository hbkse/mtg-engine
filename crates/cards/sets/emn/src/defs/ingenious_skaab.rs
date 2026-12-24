use crate::helpers::*;
use crate::ids::INGENIOUS_SKAAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Ingenious Skaab: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// {U}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGENIOUS_SKAAB,
        "Ingenious Skaab",
        "{2}{U}",
        &["Zombie", "Horror"],
        2,
        3,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("{U}: This creature gets +1/-1 until end of turn."),
    )
}
