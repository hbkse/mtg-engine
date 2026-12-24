use crate::ids::WATCHER_OF_THE_SPHERES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Watcher of the Spheres: Flying
// Creature spells with flying you cast cost {1} less to cast.
// Whenever another creature you control with flying enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_OF_THE_SPHERES,
        "Watcher of the Spheres",
        "{W}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .with_keyword(Keyword::Flying),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Flying)
                    .other(),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another creature you control with flying enters, this creature gets +1/+1 until end of turn."),
    )
}
