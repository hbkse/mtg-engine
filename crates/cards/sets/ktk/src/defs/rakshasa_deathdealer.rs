use crate::helpers::*;
use crate::ids::RAKSHASA_DEATHDEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rakshasa Deathdealer: {B}{G}: This creature gets +2/+2 until end of turn.
// {B}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKSHASA_DEATHDEALER,
        "Rakshasa Deathdealer",
        "{B}{G}",
        &["Demon"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text("{B}{G}: This creature gets +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}{G}: Regenerate this creature."),
    )
}
