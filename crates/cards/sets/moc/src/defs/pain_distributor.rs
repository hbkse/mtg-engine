use crate::helpers::*;
use crate::ids::PAIN_DISTRIBUTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pain Distributor: Menace
// Whenever a player casts their first spell each turn, they create a Treasure token.
// Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAIN_DISTRIBUTOR,
        "Pain Distributor",
        "{2}{R}",
        &["Devil", "Citizen"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 1),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Triggering,
                token("mom", token_ids::TREASURE),
                Amount::Fixed(1),
            ),
        )
        .with_text("Whenever a player casts their first spell each turn, they create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::damage(
                1,
                DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
            ),
        )
        .with_text("Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player."),
    )
}
