use crate::helpers::*;
use crate::ids::GOBLIN_TINKERER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Tinkerer: {R}, {T}: Destroy target artifact. That artifact deals damage equal to its mana value to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TINKERER,
        "Goblin Tinkerer",
        "{1}{R}",
        &["Goblin", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("{R}, {T}: Destroy target artifact. That artifact deals damage equal to its mana value to this creature."),
    )
}
