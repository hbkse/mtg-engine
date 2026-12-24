use crate::helpers::*;
use crate::ids::LEGOLAS_MASTER_ARCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legolas, Master Archer: Reach
// Whenever you cast a spell that targets Legolas, put a +1/+1 counter on Legolas.
// Whenever you cast a spell that targets a creature you don't control, Legolas deals damage equal to its power to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGOLAS_MASTER_ARCHER,
        "Legolas, Master Archer",
        "{1}{G}{G}",
        &["Elf", "Archer"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(ObjectFilter::attached_self())),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a spell that targets Legolas, put a +1/+1 counter on Legolas."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(opponents_creature())),
            vec![TargetSpec::creature().optional()],
            deals_its(Objects::This, 0, Quantity::Power),
        )
        .with_text("Whenever you cast a spell that targets a creature you don't control, Legolas deals damage equal to its power to up to one target creature."),
    )
}
