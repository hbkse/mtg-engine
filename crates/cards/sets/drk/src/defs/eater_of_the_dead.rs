use crate::helpers::*;
use crate::ids::EATER_OF_THE_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eater of the Dead: {0}: If this creature is tapped, exile target creature card from a graveyard and untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EATER_OF_THE_DEAD,
        "Eater of the Dead",
        "{4}{B}",
        &["Horror"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::when(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(true),
                },
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::Untap(Objects::This),
                ]),
            ),
        )
        .with_text("{0}: If this creature is tapped, exile target creature card from a graveyard and untap this creature."),
    )
}
