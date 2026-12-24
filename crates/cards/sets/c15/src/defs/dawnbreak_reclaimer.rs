use crate::ids::DAWNBREAK_RECLAIMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Dawnbreak Reclaimer: Flying
// At the beginning of your end step, choose a creature card in an opponent's graveyard, then that player chooses a creature card in your graveyard. You may return those cards to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    let choose = |chooser: PlayerRef, whose: ControllerFilter| {
        Effect::choose_objects(
            chooser,
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(whose),
            1,
        )
    };
    CardDefinition::creature(DAWNBREAK_RECLAIMER, "Dawnbreak Reclaimer", "{4}{W}{W}", &["Angel"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 608.2d: both are chosen as it resolves, neither targeted.
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    choose(PlayerRef::Controller, ControllerFilter::Opponent).named("chosen"),
                    choose(PlayerRef::EachOpponent, ControllerFilter::You).joining("chosen"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("chosen"),
                            n: 1,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PutOntoBattlefield {
                                what: Objects::named("chosen"),
                                owner_controls: true,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            }),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, choose a creature card in an opponent's graveyard, then that player chooses a creature card in your graveyard. You may return those cards to the battlefield under their owners' control."),
        )
}
