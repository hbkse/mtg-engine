use crate::helpers::*;
use crate::ids::MAGNUS_THE_RED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Magnus the Red: Flying
// Unearthly Power — Instant and sorcery spells you cast cost {1} less to cast for each creature token you control.
// Blade of Magnus — Whenever Magnus the Red deals combat damage to a player, create a 3/3 red Spawn creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGNUS_THE_RED, "Magnus the Red", "{3}{U}{R}", &["Demon", "Primarch"], 4, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: instant_or_sorcery_spell(),
            amount: 1,
            per: Some(creatures_you_control().token(true)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("40k", token_ids::SPAWN), 1),
            )
            .with_text("Blade of Magnus — Whenever Magnus the Red deals combat damage to a player, create a 3/3 red Spawn creature token."),
        )
}
