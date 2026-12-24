use crate::helpers::*;
use crate::ids::GORAMOU_THE_CORAL_TAKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Goramou the Coral-Taken: When Goramou enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Whenever you discard one or more land cards, you may exile one of them from your graveyard. If you do, put that card onto the battlefield tapped at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORAMOU_THE_CORAL_TAKEN, "Goramou the Coral-Taken", "{1}{R}{G}", &["Shark"], 3, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(create_blood(Amount::Fixed(1)))
                .with_text("When Goramou enters, create a Blood token."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for the cards discarded together; they are
                // `Objects::named("them")` ("one of them").
                Trigger::OneOrMore(
                    EventFilter::discarded(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard().among(Objects::named("them")),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // "If you do".
                    Effect::If {
                        condition: Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::named("exiled"),
                                what: Aggregate::Count,
                            },
                            n: 1,
                        },
                        then: Box::new(Effect::delayed(
                            DelayedAt::NextEndStep,
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: false,
                                under: None,
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            },
                        )),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("Whenever you discard one or more land cards, you may exile one of them from your graveyard. If you do, put that card onto the battlefield tapped at the beginning of the next end step."),
        )
}
