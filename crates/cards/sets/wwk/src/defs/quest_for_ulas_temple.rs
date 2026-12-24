use crate::helpers::*;
use crate::ids::QUEST_FOR_ULAS_TEMPLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Quest for Ula's Temple: At the beginning of your upkeep, you may look at the top card of your library. If it's a creature card, you may reveal it and put a quest counter on this enchantment.
// At the beginning of each end step, if there are three or more quest counters on this enchantment, you may put a Kraken, Leviathan, Octopus, or Serpent creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(QUEST_FOR_ULAS_TEMPLE, "Quest for Ula's Temple", "{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::LookAt {
                            what: top(),
                            player: PlayerRef::Controller,
                        },
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library()
                                    .with_type(CardType::Creature),
                            },
                            Effect::Optional {
                                effect: Box::new(Effect::seq(vec![
                                    Effect::Reveal(top()),
                                    put_counters(Objects::This, named("quest"), 1),
                                ])),
                            },
                        ),
                    ])),
                },
            )
            .with_text("At the beginning of your upkeep, you may look at the top card of your library. If it's a creature card, you may reveal it and put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("quest")),
                    },
                    n: 3,
                },
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .any_of(vec![
                            ObjectFilter::card_in_hand().subtype("Kraken"),
                            ObjectFilter::card_in_hand().subtype("Leviathan"),
                            ObjectFilter::card_in_hand().subtype("Octopus"),
                            ObjectFilter::card_in_hand().subtype("Serpent"),
                        ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("At the beginning of each end step, if there are three or more quest counters on this enchantment, you may put a Kraken, Leviathan, Octopus, or Serpent creature card from your hand onto the battlefield."),
        )
}
