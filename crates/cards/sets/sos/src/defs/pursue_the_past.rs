use crate::ids::PURSUE_THE_PAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Pursue the Past: You gain 2 life. You may discard a card. If you do, draw two cards.
// Flashback {2}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PURSUE_THE_PAST, "Pursue the Past", "{R}{W}")
        .with_ability(Ability::flashback("{2}{R}{W}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(2))),
                    otherwise: None,
                },
            ]),
        )
}
