use crate::helpers::*;
use crate::ids::WINTER_CYNICAL_OPPORTUNIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Winter, Cynical Opportunist: Deathtouch
// Whenever Winter attacks, mill three cards.
// Delirium — At the beginning of your end step, you may exile any number of cards from your graveyard with four or more card types among them. If you do, put a permanent card from among them onto the battlefield with a finality counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_CYNICAL_OPPORTUNIST,
        "Winter, Cynical Opportunist",
        "{2}{B}{G}",
        &["Human", "Warlock"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Whenever Winter attacks, mill three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rule 608.2d: a player can't choose to do what they can't.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: card_types_in_your_graveyard(),
                    n: 4,
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_graveyard().you_own(),
                            count: Amount::Fixed(i32::MAX),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![Together::CardTypesAtLeast(4)],
                        }
                        .named("chosen"),
                        Effect::exile(Objects::named("chosen")).named("exiled"),
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            permanent_card(FilterZone::Exile).among(Objects::named("exiled")),
                            1,
                        )
                        .named("permanent"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("permanent"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                        },
                    ])),
                },
            ),
        )
        .with_text("Delirium — At the beginning of your end step, you may exile any number of cards from your graveyard with four or more card types among them. If you do, put a permanent card from among them onto the battlefield with a finality counter on it."),
    )
}
