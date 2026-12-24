use crate::helpers::*;
use crate::ids::DETENTION_SPHERE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Detention Sphere: When this enchantment enters, you may exile target nonland permanent not named Detention Sphere and all other permanents with the same name as that permanent.
// When this enchantment leaves the battlefield, return the exiled cards to the battlefield under their owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DETENTION_SPHERE, "Detention Sphere", "{1}{W}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    nonland_permanent().with(Predicate::Not(Box::new(Predicate::Name(
                        "Detention Sphere".to_string(),
                    )))),
                )],
                Effect::Optional {
                    // Every permanent with the target's name, lands included.
                    effect: Box::new(Effect::ExileWithSource(target_and_namesakes(ObjectFilter::permanent()))),
                },
            )
            .with_text("When this enchantment enters, you may exile target nonland permanent not named Detention Sphere and all other permanents with the same name as that permanent."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::ExiledWithThis,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this enchantment leaves the battlefield, return the exiled cards to the battlefield under their owner's control."),
        )
}
