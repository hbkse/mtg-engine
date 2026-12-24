use crate::ids::AURIOK_GLAIVEMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Auriok Glaivemaster: As long as this creature is equipped, it gets +1/+1 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_GLAIVEMASTER,
        "Auriok Glaivemaster",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached_self().equipped(true),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::attached_self().equipped(true),
        Keyword::FirstStrike,
    ))
}
