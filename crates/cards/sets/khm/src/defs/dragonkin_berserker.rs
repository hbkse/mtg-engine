use crate::helpers::*;
use crate::ids::DRAGONKIN_BERSERKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dragonkin Berserker: First strike
// Boast abilities you activate cost {1} less to activate for each Dragon you control.
// Boast — {4}{R}: Create a 5/5 red Dragon creature token with flying. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONKIN_BERSERKER,
        "Dragonkin Berserker",
        "{1}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    // Rules 702.142b / 118.7a: any boast ability you activate.
    .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::Boast,
        filter: ObjectFilter::permanent(),
        amount: 1,
        for_each: Some(ObjectFilter::permanent().subtype("Dragon").you_control()),
    }))
    .with_ability(
        Ability::boast(
            vec![mana("{4}{R}")],
            vec![],
            Effect::create_tokens(token("khm", token_ids::DRAGON_5_5_RED), 1),
        )
        .with_text("Boast — {4}{R}: Create a 5/5 red Dragon creature token with flying."),
    )
}
