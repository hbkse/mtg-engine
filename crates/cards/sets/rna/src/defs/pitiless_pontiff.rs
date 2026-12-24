use crate::helpers::*;
use crate::ids::PITILESS_PONTIFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Pitiless Pontiff: {1}, Sacrifice another creature: This creature gains deathtouch and indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITILESS_PONTIFF,
        "Pitiless Pontiff",
        "{W}{B}",
        &["Vampire", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]),
        )
        .with_text("{1}, Sacrifice another creature: This creature gains deathtouch and indestructible until end of turn."),
    )
}
