use crate::helpers::*;
use crate::ids::MILLICENT_RESTLESS_REVENANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Millicent, Restless Revenant: Affinity for Spirits (This spell costs {1} less to cast for each Spirit you control.)
// Flying
// Whenever Millicent or another nontoken Spirit you control dies or deals combat damage to a player, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    // "Another nontoken Spirit you control": "nontoken" isn't about Millicent.
    let spirits = || {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent()
                .subtype("Spirit")
                .token(false)
                .you_control()
                .other(),
        ])
    };
    CardDefinition::creature(
        MILLICENT_RESTLESS_REVENANT,
        "Millicent, Restless Revenant",
        "{5}{W}{U}",
        &["Spirit", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Spirit"),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::dies(spirits()),
                Trigger::deals_damage(spirits(), Some(true), DamageRecipient::Player(Who::Any)),
            ]),
            vec![],
            Effect::create_tokens(token("voc", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever Millicent or another nontoken Spirit you control dies or deals combat damage to a player, create a 1/1 white Spirit creature token with flying."),
    )
}
