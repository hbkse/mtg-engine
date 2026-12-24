use crate::ids::RURIC_THAR_MAGECRUSHER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ruric Thar, Magecrusher: This spell can't be countered.
// Reach, vigilance, trample
// Ruric Thar has hexproof as long as they haven't dealt combat damage yet. (They can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RURIC_THAR_MAGECRUSHER,
        "Ruric Thar, Magecrusher",
        "{5}{G}{G}",
        &["Ogre", "Warrior"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        this_spell(),
    )))
    .with_keywords(&[Reach, Vigilance, Trample])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().dealt_combat_damage(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
}

/// "This spell" on the stack.
fn this_spell() -> ObjectFilter {
    ObjectFilter::spell().this()
}
