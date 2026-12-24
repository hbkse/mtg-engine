use crate::helpers::*;
use crate::ids::DUSK_LEGION_SERGEANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dusk Legion Sergeant: Menace
// {1}{B}, Sacrifice this creature: Each nontoken Vampire creature you control gains persist until end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSK_LEGION_SERGEANT,
        "Dusk Legion Sergeant",
        "{1}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::SacrificeThis],
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().subtype("Vampire").token(false)),
                Ability::persist(),
            ),
        )
        .with_text("{1}{B}, Sacrifice this creature: Each nontoken Vampire creature you control gains persist until end of turn."),
    )
}
