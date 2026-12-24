use crate::helpers::*;
use crate::ids::KRAUL_HARPOONER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kraul Harpooner: Reach
// Undergrowth — When this creature enters, choose up to one target creature you don't control with flying. This creature gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard, then you may have this creature fight that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_HARPOONER,
        "Kraul Harpooner",
        "{1}{G}",
        &["Insect", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature().with_keyword(Flying)).optional()],
            Effect::seq(vec![
                // X is determined as the ability resolves.
                Effect::Pump {
                    what: Objects::This,
                    power: undergrowth(),
                    toughness: Amount::Fixed(0),
                },
                // The choice to fight is made as it resolves.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        }),
                    },
                ),
            ]),
        )
        .with_text("Undergrowth — When this creature enters, choose up to one target creature you don't control with flying. This creature gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard, then you may have this creature fight that creature."),
    )
}
