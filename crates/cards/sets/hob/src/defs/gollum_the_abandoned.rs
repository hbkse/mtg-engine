use crate::helpers::*;
use crate::ids::GOLLUM_THE_ABANDONED;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gollum the Abandoned: Gollum can't block.
// When Gollum enters, exile up to one target card from an opponent's graveyard. Each opponent loses 2 life.
// {2}, Sacrifice an artifact or creature: Return this card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLLUM_THE_ABANDONED,
        "Gollum the Abandoned",
        "{1}{B}",
        &["Halfling", "Horror"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(
                mtg_engine_core::target::ControllerFilter::Opponent,
            ))
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                lose(2, PlayerRef::EachOpponent),
            ]),
        )
        .with_text("When Gollum enters, exile up to one target card from an opponent's graveyard. Each opponent loses 2 life."),
    )
    // Rule 113.6: the ability works from the graveyard.
    .with_ability(
        from_graveyard(
            vec![mana("{2}"), Cost::SacrificeMatching(artifact_or_creature())],
            vec![],
            Effect::ReturnToHand(Objects::This),
            true,
        )
        .with_text("{2}, Sacrifice an artifact or creature: Return this card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
