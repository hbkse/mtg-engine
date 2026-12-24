use crate::helpers::*;
use crate::ids::MORTIPEDE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mortipede: {2}{G}: All creatures able to block this creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORTIPEDE, "Mortipede", "{3}{B}", &["Insect"], 4, 1).with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::AllAbleToBlockDoSo),
        )
        .with_text("{2}{G}: All creatures able to block this creature this turn do so."),
    )
}
