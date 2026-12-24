use crate::helpers::*;
use crate::ids::BANISHING_SLASH;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Banishing Slash: Destroy up to one target artifact, enchantment, or tapped creature. Then if you control an artifact and an enchantment, create a 2/2 white Samurai creature token with vigilance.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(BANISHING_SLASH, "Banishing Slash", "{W}{W}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                any().with_type(CardType::Artifact),
                any().with_type(CardType::Enchantment),
                any().with_type(CardType::Creature).tapped(true),
            ]))
            .optional(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::All(vec![
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                    control_at_least(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        1,
                    ),
                ]),
                Effect::create_tokens(token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE), 1),
            ),
        ]),
    )
}
