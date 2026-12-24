use crate::helpers::*;
use crate::ids::SHARDING_SPHINX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Sharding Sphinx: Flying
// Whenever an artifact creature you control deals combat damage to a player, you may create a 1/1 blue Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARDING_SPHINX,
        "Sharding Sphinx",
        "{4}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("ala", token_ids::THOPTER_1_1_BLUE),
                    1,
                )),
            },
        )
        .with_text("Whenever an artifact creature you control deals combat damage to a player, you may create a 1/1 blue Thopter artifact creature token with flying."),
    )
}
