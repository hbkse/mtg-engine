use crate::helpers::*;
use crate::ids::DON_RAPH_HARD_SCIENCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Don & Raph, Hard Science: Menace
// Whenever Don & Raph attack, the next noncreature spell you cast this turn has affinity for artifacts. (It costs {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DON_RAPH_HARD_SCIENCE,
        "Don & Raph, Hard Science",
        "{1}{U/R}{U/R}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Keyword(Keyword::Menace))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::NextSpellThisTurn {
                spells: noncreature_spell(),
                ability: Box::new(Ability::Affinity(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )),
            },
        )
        .with_text("Whenever Don & Raph attack, the next noncreature spell you cast this turn has affinity for artifacts."),
    )
}
