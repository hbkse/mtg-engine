use crate::helpers::*;
use crate::ids::WISPDRINKER_VAMPIRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wispdrinker Vampire: Flying
// Whenever another creature you control with power 2 or less enters, each opponent loses 1 life and you gain 1 life.
// {5}{W}{B}: Creatures you control with power 2 or less gain deathtouch and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WISPDRINKER_VAMPIRE,
        "Wispdrinker Vampire",
        "{2}{W}{B}",
        &["Vampire", "Rogue"],
        2,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().max_power(2)),
            vec![],
            drain(1),
        )
        .with_text("Whenever another creature you control with power 2 or less enters, each opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{5}{W}{B}"))],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().max_power(2)),
                    Deathtouch,
                ),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().max_power(2)),
                    Lifelink,
                ),
            ]),
        )
        .with_text("{5}{W}{B}: Creatures you control with power 2 or less gain deathtouch and lifelink until end of turn."),
    )
}
