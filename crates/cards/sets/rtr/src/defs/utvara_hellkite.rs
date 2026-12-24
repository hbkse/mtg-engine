use crate::helpers::*;
use crate::ids::UTVARA_HELLKITE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Utvara Hellkite: Flying
// Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UTVARA_HELLKITE, "Utvara Hellkite", "{6}{R}{R}", &["Dragon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::permanent().subtype("Dragon").you_control()),
                ),
                vec![],
                Effect::create_tokens(token("rtr", token_ids::DRAGON_6_6_RED), 1),
            )
            .with_text("Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token with flying."),
        )
}
