use crate::ids::STRAFE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Strafe: Strafe deals 3 damage to target nonred creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRAFE, "Strafe", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().with(
            Predicate::Not(Box::new(Predicate::Color(vec![Color::Red]))),
        ))],
        Effect::damage(3, 0),
    )
}
