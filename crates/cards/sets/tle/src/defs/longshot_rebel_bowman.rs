use crate::helpers::*;
use crate::ids::LONGSHOT_REBEL_BOWMAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;

// Longshot, Rebel Bowman: Reach (This creature can block creatures with flying.)
// Noncreature spells you cast cost {1} less to cast.
// Whenever you cast a noncreature spell, Longshot deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONGSHOT_REBEL_BOWMAN,
        "Longshot, Rebel Bowman",
        "{3}{R}",
        &["Human", "Rebel", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: noncreature_spell(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            damage_each_opponent(2),
        )
        .with_text(
            "Whenever you cast a noncreature spell, Longshot deals 2 damage to each opponent.",
        ),
    )
}
