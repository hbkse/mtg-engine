use crate::helpers::*;
use crate::ids::PHANTASMAGORIAN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Phantasmagorian: When you cast this spell, any player may discard three cards. If a player does, counter Phantasmagorian.
// Discard three cards: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAGORIAN,
        "Phantasmagorian",
        "{5}{B}{B}",
        &["Horror"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Discard { count: 3 },
                    then: Some(Box::new(Effect::counter(Objects::Triggering))),
                    otherwise: None,
                }),
            },
        )
        .with_text("When you cast this spell, any player may discard three cards. If a player does, counter Phantasmagorian."),
    )
    .with_ability(
        from_graveyard(
            vec![Cost::discard_cards(ObjectFilter::card_in_hand(), 3, vec![])],
            vec![],
            Effect::ReturnToHand(Objects::This),
            false,
        )
        .with_text("Discard three cards: Return this card from your graveyard to your hand."),
    )
}
