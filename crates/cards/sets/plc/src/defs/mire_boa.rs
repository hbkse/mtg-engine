use crate::helpers::*;
use crate::ids::MIRE_BOA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mire Boa: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {G}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRE_BOA, "Mire Boa", "{1}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
}
