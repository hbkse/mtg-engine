use crate::helpers::*;
use crate::ids::PESTILENT_WOLF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pestilent Wolf: {2}{G}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PESTILENT_WOLF, "Pestilent Wolf", "{1}{G}", &["Wolf"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            )
            .with_text("{2}{G}: This creature gains deathtouch until end of turn."),
        )
}
