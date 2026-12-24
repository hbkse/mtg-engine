use crate::helpers::*;
use crate::ids::JUBILANT_SKYBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Jubilant Skybonder: Flying
// Creatures you control with flying have "Spells your opponents cast that target this creature cost {2} more to cast."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUBILANT_SKYBONDER,
        "Jubilant Skybonder",
        "{1}{W/U}{W/U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_keyword(Keyword::Flying),
        ability: Box::new(Ability::Static(StaticAbility::TargetingThisCostsMore {
            casters: Who::Opponent,
            amount: 2,
        })),
    }))
}
