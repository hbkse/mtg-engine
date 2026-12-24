use crate::helpers::*;
use crate::ids::RIVER_BOA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// River Boa: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_BOA, "River Boa", "{1}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::Islandwalk])
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
}
