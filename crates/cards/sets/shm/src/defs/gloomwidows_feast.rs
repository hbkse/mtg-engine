use crate::helpers::*;
use crate::ids::GLOOMWIDOWS_FEAST;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Gloomwidow's Feast: Destroy target creature with flying. If that creature was blue or black, create a 1/2 green Spider creature token with reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLOOMWIDOWS_FEAST, "Gloomwidow's Feast", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with(Predicate::Keyword(Keyword::Flying)),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2c: the creature as it was (a card in the graveyard
            // keeps its colors).
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .color(Color::Blue)
                        .color(Color::Black),
                },
                Effect::create_tokens(token("shm", token_ids::SPIDER_1_2_GREEN), 1),
            ),
        ]),
    )
}
