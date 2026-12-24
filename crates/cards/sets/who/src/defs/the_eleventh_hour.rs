use crate::helpers::{strings, token, token_copy};
use crate::ids::THE_ELEVENTH_HOUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Eleventh Hour: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle.
// II — Create a Food token and a 1/1 white Human creature token with "Doctor spells you cast cost {1} less to cast."
// III — Create a token that's a copy of target creature, except it's a legendary Alien named Prisoner Zero.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_ELEVENTH_HOUR, "The Eleventh Hour", "{3}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Doctor"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("I — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("who", token_ids::FOOD), 1),
                    Effect::create_tokens(
                        token("who", token_ids::HUMAN_1_1_WHITE_DOCTOR_SPELLS_YOU_CAST),
                        1,
                    ),
                ]),
            )
            .with_text("II — Create a Food token and a 1/1 white Human creature token with \"Doctor spells you cast cost {1} less to cast.\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature()],
                // Rule 707.9b. It keeps its card types and loses every subtype
                // but Alien (rulings).
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        name: Some("Prisoner Zero".to_string()),
                        set_subtypes: Some(strings(&["Alien"])),
                        add_supertypes: vec![Supertype::Legendary],
                        ..Default::default()
                    },
                ),
            )
            .with_text("III — Create a token that's a copy of target creature, except it's a legendary Alien named Prisoner Zero."),
        )
}
