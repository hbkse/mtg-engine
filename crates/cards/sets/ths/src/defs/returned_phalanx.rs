use crate::helpers::*;
use crate::ids::RETURNED_PHALANX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Returned Phalanx: Defender
// {1}{U}: This creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RETURNED_PHALANX,
        "Returned Phalanx",
        "{1}{B}",
        &["Zombie", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            // Rule 702.3b.
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("{1}{U}: This creature can attack this turn as though it didn't have defender."),
    )
}
