use crate::ids::BURNING_CURIOSITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};

// Burning Curiosity: As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a creature you control.)
// Exile the top two cards of your library. If this spell's additional cost was paid, exile the top three cards instead. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURNING_CURIOSITY, "Burning Curiosity", "{2}{R}")
        // Rule 118.8b: an optional additional cost.
        .with_ability(Ability::OptionalAdditionalCost(Cost::blight(1)))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::IfElse {
                        condition: Box::new(Condition::AdditionalCostPaid),
                        then: Box::new(Amount::Fixed(3)),
                        otherwise: Box::new(Amount::Fixed(2)),
                    }),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
}
