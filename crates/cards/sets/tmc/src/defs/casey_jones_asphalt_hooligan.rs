use crate::helpers::*;
use crate::ids::CASEY_JONES_ASPHALT_HOOLIGAN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Casey Jones, Asphalt Hooligan: Double strike (This creature deals both first-strike and regular combat damage.)
// {4}: Double Casey Jones's power until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASEY_JONES_ASPHALT_HOOLIGAN,
        "Casey Jones, Asphalt Hooligan",
        "{2}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        // Rule 602.1b: any player may activate it and pays its cost.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            ..ActivatedAbility::new(
                vec![mana("{4}")],
                vec![],
                Effect::double_power(Objects::This),
            )
        })
        .with_text("{4}: Double Casey Jones's power until end of turn. Any player may activate this ability."),
    )
}
