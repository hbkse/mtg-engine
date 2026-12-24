use crate::helpers::*;
use crate::ids::DANIELS_TEMPORAL_AGENT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Daniels, Temporal Agent: When Daniels enters, return target creature card from your graveyard to your hand.
// {2}, Put this card from your graveyard on the bottom of your library: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANIELS_TEMPORAL_AGENT,
        "Daniels, Temporal Agent",
        "{2}{B/G}{B/G}",
        &["Human", "Advisor"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When Daniels enters, return target creature card from your graveyard to your hand.",
        ),
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}"), Cost::PutThisOnBottomOfLibrary],
        Effect::gain_life(2),
        None,
        "{2}, Put this card from your graveyard on the bottom of your library: You gain 2 life.",
    ))
}
