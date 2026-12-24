use crate::helpers::*;
use crate::ids::MIRRI_WEATHERLIGHT_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mirri, Weatherlight Duelist: First strike
// Whenever Mirri attacks, each opponent can't block with more than one creature this combat.
// As long as Mirri is tapped, no more than one creature can attack you each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRI_WEATHERLIGHT_DUELIST,
        "Mirri, Weatherlight Duelist",
        "{1}{G}{W}",
        &["Cat", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        // Two players: only an opponent, the defending player, blocks in a
        // combat of yours, so the limit on this combat's blockers is theirs.
        Ability::when_attacks(Effect::UntilEndOfCombat(Box::new(Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::MaxBlockersEachCombat { n: 1 },
        ))))
        .with_text("Whenever Mirri attacks, each opponent can't block with more than one creature this combat."),
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(true),
        },
        StaticAbility::MaxAttackersEachCombat {
            n: 1,
            defending: Some(Who::You),
        },
    ))
}
