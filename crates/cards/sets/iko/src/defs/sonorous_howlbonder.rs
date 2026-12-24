use crate::helpers::*;
use crate::ids::SONOROUS_HOWLBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sonorous Howlbonder: Menace
// Each creature you control with menace can't be blocked except by three or more creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SONOROUS_HOWLBONDER,
        "Sonorous Howlbonder",
        "{1}{B/R}{B/R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_keyword(Keyword::Menace),
        ability: Box::new(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MinBlockers(3),
        })),
    }))
}
