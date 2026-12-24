use crate::helpers::*;
use crate::ids::INGENUITY_ENGINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ingenuity Engine: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// {1}, {T}, Sacrifice an artifact: Return target artifact you control to its owner's hand.
pub fn card() -> CardDefinition {
    let your_artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::artifact(INGENUITY_ENGINE, "Ingenuity Engine", "{7}")
        .with_ability(Ability::cascade())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(your_artifact()),
                ],
                vec![TargetSpec::object(your_artifact())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}, {T}, Sacrifice an artifact: Return target artifact you control to its owner's hand."),
        )
}
