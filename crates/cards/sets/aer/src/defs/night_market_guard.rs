use crate::ids::NIGHT_MARKET_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Night Market Guard: This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_MARKET_GUARD,
        "Night Market Guard",
        "{3}",
        &["Construct"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
