use crate::ids::COMMANDER_EESHA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Commander Eesha: Flying, protection from creatures
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMANDER_EESHA,
        "Commander Eesha",
        "{2}{W}{W}",
        &["Bird", "Soldier"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
    ))
}
