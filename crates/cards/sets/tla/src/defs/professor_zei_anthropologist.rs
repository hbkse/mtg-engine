use crate::helpers::*;
use crate::ids::PROFESSOR_ZEI_ANTHROPOLOGIST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Professor Zei, Anthropologist: {T}, Discard a card: Draw a card.
// {1}, {T}, Sacrifice Professor Zei: Return target instant or sorcery card from your graveyard to your hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSOR_ZEI_ANTHROPOLOGIST,
        "Professor Zei, Anthropologist",
        "{U/R}{U/R}",
        &["Human", "Advisor", "Ally"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
        })
        .with_text("{1}, {T}, Sacrifice Professor Zei: Return target instant or sorcery card from your graveyard to your hand. Activate only during your turn."),
    )
}
