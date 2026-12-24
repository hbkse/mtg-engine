use crate::ids::BLACKSMITHS_SKILL;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Blacksmith's Skill: Target permanent gains hexproof and indestructible until end of turn. If it's an artifact creature, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLACKSMITHS_SKILL, "Blacksmith's Skill", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature()
                        .with(Predicate::Type(vec![CardType::Artifact])),
                },
                Effect::pump(0, 2, 2),
            ),
        ]),
    )
}
