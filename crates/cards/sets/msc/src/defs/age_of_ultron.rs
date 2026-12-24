use crate::helpers::*;
use crate::ids::AGE_OF_ULTRON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Age of Ultron: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — For each opponent, destroy up to one target nonartifact creature that player controls.
// II — For each opponent, you create a 2/2 colorless Robot Villain artifact creature token.
// III — Artifact creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    let artifact_creatures = || {
        Objects::Matching(creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])))
    };
    CardDefinition::saga(AGE_OF_ULTRON, "Age of Ultron", "{4}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![
                    TargetSpec::object(
                        ObjectFilter::creature()
                            .not_type(CardType::Artifact)
                            .opponent_controls(),
                    )
                    .one_per_controller(),
                ],
                Effect::Destroy(Objects::EachTarget),
            )
            .with_text("I — For each opponent, destroy up to one target nonartifact creature that player controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Two players: one opponent, so one token.
                Effect::create_tokens(token("msc", token_ids::ROBOT_VILLAIN), 1),
            )
            .with_text("II — For each opponent, you create a 2/2 colorless Robot Villain artifact creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::call("creatures", artifact_creatures()),
                    Effect::gain_keyword(Objects::named("creatures"), Keyword::Deathtouch),
                    plus_one_counter(Objects::named("creatures")),
                ]),
            )
            .with_text("III — Artifact creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on each of them."),
        )
}
