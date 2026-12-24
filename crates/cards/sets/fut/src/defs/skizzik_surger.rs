use crate::ids::SKIZZIK_SURGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skizzik Surger: Haste
// Echo—Sacrifice two lands. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIZZIK_SURGER,
        "Skizzik Surger",
        "{4}{R}{R}",
        &["Elemental"],
        6,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo_with(
        ResolutionCost::SacrificeSeveral {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: 2,
        },
        "Echo—Sacrifice two lands.",
    ))
}
