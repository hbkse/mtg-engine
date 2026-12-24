use crate::helpers::*;
use crate::ids::WKABI_SHIELD_OF_THE_NATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// W'Kabi, Shield of the Nation: Vigilance
// Whenever you attack with your commander, if you control an artifact with mana value 4 or greater, create a 4/4 green Rhino creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WKABI_SHIELD_OF_THE_NATION, "W'Kabi, Shield of the Nation", "{1}{G}", &["Human", "Warrior", "Hero"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered_if(
                // Rule 903.3: a commander you own; outside a Commander game
                // there is none.
                Trigger::attack_with(
                    Who::You,
                    ObjectFilter::creature()
                        .commander()
                        .owned_by(ControllerFilter::You),
                    1,
                ),
                you_control_one(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .min_mana_value(4),
                ),
                vec![],
                Effect::create_tokens(token("msc", token_ids::RHINO), 1),
            )
            .with_text("Whenever you attack with your commander, if you control an artifact with mana value 4 or greater, create a 4/4 green Rhino creature token with trample."),
        )
}
