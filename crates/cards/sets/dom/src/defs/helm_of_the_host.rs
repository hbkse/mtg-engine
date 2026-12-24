use crate::helpers::*;
use crate::ids::HELM_OF_THE_HOST;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Helm of the Host: At the beginning of combat on your turn, create a token that's a copy of equipped creature, except the token isn't legendary. That token gains haste.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HELM_OF_THE_HOST, "Helm of the Host", "{4}", "{5}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    token_copy(
                        Objects::Matching(ObjectFilter::attached()),
                        CopyExceptions {
                            not_legendary: true,
                            ..Default::default()
                        },
                    ).named("created"),
                    // Rule 611.2a: indefinitely, and not copiable.
                    gains_keyword_indefinitely(
                        Objects::named("created"),
                        mtg_engine_core::ability::Keyword::Haste,
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, create a token that's a copy of equipped creature, except the token isn't legendary. That token gains haste."),
        )
}
