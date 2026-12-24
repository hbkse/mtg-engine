use crate::ids::ZURS_WEIRDING;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ControllerFilter;

// Zur's Weirding: Players play with their hands revealed.
// If a player would draw a card, they reveal it instead. Then any other player may pay 2 life. If a player does, put that card into its owner's graveyard. Otherwise, that player draws a card.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::ThatPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(ZURS_WEIRDING, "Zur's Weirding", "{3}{U}")
        // Rule 701.20a.
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::PlayWithHandRevealed),
        }))
        // Rules 614.1a / 614.11: the draw that follows isn't replaced again
        // (614.5).
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::Any,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::PayOrElse {
                    payer: PlayerRef::EachOtherThanThatPlayer,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::PutIntoGraveyard(top()))),
                    otherwise: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    })),
                },
            ]))),
        }))
}
