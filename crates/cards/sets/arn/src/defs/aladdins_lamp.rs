use crate::helpers::*;
use crate::ids::ALADDINS_LAMP;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Aladdin's Lamp: {X}, {T}: The next time you would draw a card this turn, instead look at the top X cards of your library, put all but one of them on the bottom of your library in a random order, then draw a card. X can't be 0.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALADDINS_LAMP, "Aladdin's Lamp", "{10}").with_ability(
        Ability::Activated(ActivatedAbility {
            // Rules 107.3a / 602.2b: "X can't be 0", checked with the X
            // announced.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![mana("{X}"), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::Draw {
                        who: Who::You,
                        condition: None,
                        already_drawn: 0,
                    },
                    instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                        Effect::seq(vec![
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::TopOfLibraryAmount(Amount::X),
                                filter: ObjectFilter::card_in_library(),
                                min: 1,
                                max: 1,
                                destination: CardDestination::TopOfLibrary,
                                rest: RestDestination::BottomOfLibraryRandomOrder,
                                together: vec![],
                            },
                            Effect::DrawCards {
                                player: PlayerRef::Controller,
                                count: Amount::Fixed(1),
                            },
                        ]),
                    )))),
                })]),
            )
        })
        .with_text("{X}, {T}: The next time you would draw a card this turn, instead look at the top X cards of your library, put all but one of them on the bottom of your library in a random order, then draw a card. X can't be 0."),
    )
}
