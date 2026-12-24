use crate::helpers::*;
use crate::ids::THE_SIBSIG_CEREMONY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// The Sibsig Ceremony: Creature spells you cast cost {2} less to cast.
// Whenever a creature you control enters, if you cast it, destroy that creature, then create a 2/2 black Zombie Druid creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_SIBSIG_CEREMONY, "The Sibsig Ceremony", "{B}{B}{B}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(mtg_engine_core::card::CardType::Creature),
            amount: 2,
            per: None,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(creatures_you_control()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::permanent().cast_by(ControllerFilter::You),
                },
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Triggering),
                    Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 1),
                ]),
            )
            .with_text("Whenever a creature you control enters, if you cast it, destroy that creature, then create a 2/2 black Zombie Druid creature token."),
        )
}
