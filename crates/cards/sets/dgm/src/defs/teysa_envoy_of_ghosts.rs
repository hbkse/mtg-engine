use crate::helpers::*;
use crate::ids::TEYSA_ENVOY_OF_GHOSTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Teysa, Envoy of Ghosts: Vigilance, protection from creatures
// Whenever a creature deals combat damage to you, destroy that creature. Create a 1/1 white and black Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEYSA_ENVOY_OF_GHOSTS, "Teysa, Envoy of Ghosts", "{5}{W}{B}", &["Human", "Advisor"], 4, 4).legendary().with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        ))
        .with_ability(
            // Rule 608.2c: the token is made even if the creature isn't
            // destroyed.
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    Some(true),
                    DamageRecipient::Player(Who::You),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Triggering),
                    Effect::create_tokens(token("dgm", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
                ]),
            )
            .with_text("Whenever a creature deals combat damage to you, destroy that creature. Create a 1/1 white and black Spirit creature token with flying."),
        )
}
