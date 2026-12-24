use crate::ids::WARMONGERS_CHARIOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warmonger's Chariot: Equipped creature gets +2/+2.
// As long as equipped creature has defender, it can attack as though it didn't have defender.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WARMONGERS_CHARIOT, "Warmonger's Chariot", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::creature().with_keyword(Keyword::Defender),
            },
            StaticAbility::AttackAsThoughNoDefender {
                filter: ObjectFilter::attached(),
            },
        ))
}
