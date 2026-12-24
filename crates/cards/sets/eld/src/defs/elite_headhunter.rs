use crate::helpers::*;
use crate::ids::ELITE_HEADHUNTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elite Headhunter: Menace (This creature can't be blocked except by two or more creatures.)
// {B/R}{B/R}{B/R}, Sacrifice another creature or an artifact: This creature deals 2 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_HEADHUNTER,
        "Elite Headhunter",
        "{B/R}{B/R}{B/R}{B/R}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated(
            vec![
                mana("{B/R}{B/R}{B/R}"),
                Cost::SacrificeMatching(
                    // "Another" qualifies only the creature (Elite Headhunter ruling).
                    ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    ]),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Planeswalker),
            )],
            mtg_engine_core::effect::Effect::damage(2, 0),
        )
        .with_text("{B/R}{B/R}{B/R}, Sacrifice another creature or an artifact: This creature deals 2 damage to target creature or planeswalker."),
    )
}
