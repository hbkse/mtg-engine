use crate::ids::SKYHUNTER_CUB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skyhunter Cub: As long as this creature is equipped, it gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYHUNTER_CUB,
        "Skyhunter Cub",
        "{2}{W}",
        &["Cat", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached_self().equipped(true),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::attached_self().equipped(true),
        Keyword::Flying,
    ))
}
