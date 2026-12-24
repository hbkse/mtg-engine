use crate::ids::HUNTERS_BLOWGUN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Hunter's Blowgun: Equipped creature gets +1/+1.
// Equipped creature has deathtouch during your turn. Otherwise, it has reach.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HUNTERS_BLOWGUN, "Hunter's Blowgun", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Reach)),
            },
        ))
}
