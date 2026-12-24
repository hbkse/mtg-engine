use crate::ids::PROFANE_MEMENTO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Profane Memento: Whenever a creature card is put into an opponent's graveyard from anywhere, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PROFANE_MEMENTO, "Profane Memento", "{1}").with_ability(
        Ability::triggered(
            // Rule 404.2: a card goes to its owner's graveyard; a token
            // isn't a card.
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .with_type(Creature)
                    .token(false),
                FilterZone::Any,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature card is put into an opponent's graveyard from anywhere, you gain 1 life."),
    )
}
