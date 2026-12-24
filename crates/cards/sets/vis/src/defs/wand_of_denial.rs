use crate::ids::WAND_OF_DENIAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wand of Denial: {T}: Look at the top card of target player's library. If it's a nonland card, you may pay 2 life. If you do, put it into that player's graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(WAND_OF_DENIAL, "Wand of Denial", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 701.20e: only you see it.
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Life {
                            amount: Amount::Fixed(2),
                        },
                        then: Some(Box::new(Effect::PutIntoGraveyard(top()))),
                        otherwise: None,
                    },
                ),
            ]),
        )
        .with_text("{T}: Look at the top card of target player's library. If it's a nonland card, you may pay 2 life. If you do, put it into that player's graveyard."),
    )
}
