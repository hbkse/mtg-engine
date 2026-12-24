use crate::ids::POISON_THE_CUP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Poison the Cup: Destroy target creature. If this spell was foretold, scry 2.
// Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(POISON_THE_CUP, "Poison the Cup", "{1}{B}{B}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 702.143c.
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().with(Predicate::WasForetold),
                    },
                    then: Box::new(Effect::scry(2)),
                    otherwise: None,
                },
            ]),
        )
        .with_ability(Ability::foretell("{1}{B}"))
}
