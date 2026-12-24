use crate::ids::DRUDGE_SKELETONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Drudge Skeletons: {B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUDGE_SKELETONS,
        "Drudge Skeletons",
        "{1}{B}",
        &["Skeleton"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(
                mtg_engine_core::mana::ManaCost::parse("{B}").unwrap(),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}: Regenerate this creature."),
    )
}
