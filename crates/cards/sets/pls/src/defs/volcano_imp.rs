use crate::helpers::*;
use crate::ids::VOLCANO_IMP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Volcano Imp: Flying
// {1}{R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOLCANO_IMP, "Volcano Imp", "{3}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{1}{R}: This creature gains first strike until end of turn."),
        )
}
