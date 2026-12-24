use crate::helpers::*;
use crate::ids::TYRANID_HARRIDAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tyranid Harridan: Flying, ward {4}
// Shrieking Gargoyles — Whenever this creature or another Tyranid you control deals combat damage to a player, create a 1/1 blue Tyranid Gargoyle creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TYRANID_HARRIDAN, "Tyranid Harridan", "{4}{G}{U}", &["Tyranid"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ward("{4}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::permanent().subtype("Tyranid").you_control(),
                    ]),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("40k", token_ids::TYRANID_GARGOYLE), 1),
            )
            .with_text("Shrieking Gargoyles — Whenever this creature or another Tyranid you control deals combat damage to a player, create a 1/1 blue Tyranid Gargoyle creature token with flying."),
        )
}
