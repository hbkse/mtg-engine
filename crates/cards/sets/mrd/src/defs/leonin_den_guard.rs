use crate::ids::LEONIN_DEN_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leonin Den-Guard: As long as this creature is equipped, it gets +1/+1 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_DEN_GUARD,
        "Leonin Den-Guard",
        "{1}{W}",
        &["Cat", "Soldier"],
        1,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached_self().equipped(true),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::attached_self().equipped(true),
        Keyword::Vigilance,
    ))
}
