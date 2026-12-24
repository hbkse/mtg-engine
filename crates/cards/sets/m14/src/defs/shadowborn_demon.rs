use crate::helpers::*;
use crate::ids::SHADOWBORN_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shadowborn Demon: Flying
// When this creature enters, destroy target non-Demon creature.
// At the beginning of your upkeep, if there are fewer than six creature cards in your graveyard, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWBORN_DEMON,
        "Shadowborn Demon",
        "{3}{B}{B}",
        &["Demon"],
        5,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Demon"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target non-Demon creature."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 6,
            })),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, if there are fewer than six creature cards in your graveyard, sacrifice a creature."),
    )
}
