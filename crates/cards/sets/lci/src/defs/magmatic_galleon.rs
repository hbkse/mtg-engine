use crate::helpers::*;
use crate::ids::MAGMATIC_GALLEON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magmatic Galleon: When this Vehicle enters, it deals 5 damage to target creature an opponent controls.
// Whenever one or more creatures your opponents control are dealt excess noncombat damage, create a Treasure token.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGMATIC_GALLEON, "Magmatic Galleon", "{3}{R}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::damage(5, 0),
            )
            .with_text("When this Vehicle enters, it deals 5 damage to target creature an opponent controls."),
        )
        .with_ability(
            // Rule 603.2c: once for all the creatures dealt it at the same time.
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .object(ObjectFilter::creature().opponent_controls())
                        .with(EventPredicate::Combat(false))
                        .with(EventPredicate::Excess),
                ),
                vec![],
                Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
            )
            .with_text("Whenever one or more creatures your opponents control are dealt excess noncombat damage, create a Treasure token."),
        )
        .with_ability(Ability::crew(2))
}
