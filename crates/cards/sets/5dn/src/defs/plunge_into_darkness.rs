use crate::helpers::*;
use crate::ids::PLUNGE_INTO_DARKNESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Plunge into Darkness: Choose one —
// • Sacrifice any number of creatures. You gain 3 life for each creature sacrificed this way.
// • Pay any amount of life, then look at that many cards from the top of your library. Put one of those cards into your hand and exile the rest.
// Entwine {B} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLUNGE_INTO_DARKNESS, "Plunge into Darkness", "{1}{B}")
        .with_ability(Ability::entwine("{B}"))
        .modal(vec![
            (
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(PlayerRef::Controller, creatures_you_control())
                        .named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Scaled(Box::new(Amount::named("sacrificed")), 3),
                    },
                ]),
            ),
            (
                vec![],
                Effect::seq(vec![
                    // Rule 119.4: no more life than you have.
                    Effect::ChooseNumber {
                        min: 0,
                        max: Some(Amount::LifeOf(PlayerRef::Controller)),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Life {
                            amount: Amount::ChosenNumber,
                        },
                        then: Some(Box::new(Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::TopOfLibraryAmount(Amount::ChosenNumber),
                            filter: ObjectFilter::card_in_library(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::Exile,
                            together: vec![],
                        })),
                        otherwise: None,
                    },
                ]),
            ),
        ])
}
