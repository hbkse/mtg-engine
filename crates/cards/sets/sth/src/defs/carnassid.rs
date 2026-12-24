use crate::helpers::*;
use crate::ids::CARNASSID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Carnassid: Trample
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARNASSID, "Carnassid", "{4}{G}{G}", &["Beast"], 5, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{G}: Regenerate this creature."),
        )
}
