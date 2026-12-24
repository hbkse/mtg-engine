use crate::helpers::*;
use crate::ids::GHOST_SHIP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ghost Ship: Flying
// {U}{U}{U}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOST_SHIP, "Ghost Ship", "{2}{U}{U}", &["Spirit"], 2, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}{U}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{U}{U}{U}: Regenerate this creature."),
        )
}
