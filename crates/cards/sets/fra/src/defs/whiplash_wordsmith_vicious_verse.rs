use crate::helpers::*;
use crate::ids::WHIPLASH_WORDSMITH_VICIOUS_VERSE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Whiplash Wordsmith: This creature enters prepared. As long as an opponent was dealt noncombat damage this turn, this creature has flying and haste.
// // Vicious Verse: Vicious Verse deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIPLASH_WORDSMITH_VICIOUS_VERSE,
        "Whiplash Wordsmith",
        "{3}{B/R}",
        &["Vampire", "Sorcerer"],
        3,
        3,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(self_static(
        Condition::opponent_dealt_noncombat_damage(mtg_engine_core::event::Window::ThisTurn),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
    .with_ability(self_static(
        Condition::opponent_dealt_noncombat_damage(mtg_engine_core::event::Window::ThisTurn),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Haste)),
        },
    ))
    .with_prepare_spell(vicious_verse(WHIPLASH_WORDSMITH_VICIOUS_VERSE))
}
