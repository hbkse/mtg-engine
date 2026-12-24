use crate::helpers::*;
use crate::ids::BOG_NAUGHTY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bog Naughty: Flying
// {2}{B}, Sacrifice a Food: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_NAUGHTY, "Bog Naughty", "{3}{B}{B}", &["Faerie"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Food").you_control(),
                    ),
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, -3, -3),
            )
            .with_text("{2}{B}, Sacrifice a Food: Target creature gets -3/-3 until end of turn."),
        )
}
