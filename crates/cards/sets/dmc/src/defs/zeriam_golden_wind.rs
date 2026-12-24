use crate::helpers::*;
use crate::ids::ZERIAM_GOLDEN_WIND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Zeriam, Golden Wind: Flying
// Whenever a Griffin you control deals combat damage to a player, create a 2/2 white Griffin creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZERIAM_GOLDEN_WIND, "Zeriam, Golden Wind", "{3}{W}", &["Griffin"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Griffin").you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("dmc", token_ids::GRIFFIN), 1),
            )
            .with_text("Whenever a Griffin you control deals combat damage to a player, create a 2/2 white Griffin creature token with flying."),
        )
}
