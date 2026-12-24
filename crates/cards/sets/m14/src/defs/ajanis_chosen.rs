use crate::helpers::*;
use crate::ids::AJANIS_CHOSEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ajani's Chosen: Whenever an enchantment you control enters, create a 2/2 white Cat creature token. If that enchantment is an Aura, you may attach it to the token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AJANIS_CHOSEN,
        "Ajani's Chosen",
        "{2}{W}{W}",
        &["Cat", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m14", token_ids::CAT_2_2_WHITE), 1).named("created"),
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().subtype("Aura"),
                    },
                    then: Box::new(Effect::Optional {
                        // Rule 701.3a: attach it to the token.
                        effect: Box::new(Effect::Attach {
                            what: Objects::Triggering,
                            to: Objects::named("created"),
                        }),
                    }),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever an enchantment you control enters, create a 2/2 white Cat creature token. If that enchantment is an Aura, you may attach it to the token."),
    )
}
