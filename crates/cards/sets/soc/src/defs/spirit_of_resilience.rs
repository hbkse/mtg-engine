use crate::helpers::*;
use crate::ids::SPIRIT_OF_RESILIENCE;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spirit of Resilience: Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then you may have this creature become a copy of an artifact or creature card from among those cards until end of turn.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    // Rules 400.7 / 707.2 / 712.8a: the cards, whatever they are by now (a
    // permanent that entered as a copy or transformed, a spell).
    let artifact_or_creature_card =
        any().card_it_is(any().any_type(&[CardType::Artifact, CardType::Creature]));
    CardDefinition::creature(
        SPIRIT_OF_RESILIENCE,
        "Spirit of Resilience",
        "{2}{R}",
        &["Spirit", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            cards_leave_your_graveyard(),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::ForEachObject {
                    what: Objects::named("them"),
                    effect: Box::new(Effect::when(
                        Condition::Matches {
                            what: Objects::Affected,
                            filter: artifact_or_creature_card,
                        },
                        Effect::ChooseOneOf(Objects::Affected).joining("found"),
                    )),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("found"),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseOneOf(Objects::named("found")).named("chosen"),
                            Effect::BecomeCopy {
                                what: Objects::This,
                                of: Objects::named("chosen"),
                                except: CopyExceptions {
                                    of_card: true,
                                    ..Default::default()
                                },
                                keep_this_ability: false,
                                until_end_of_turn: true,
                            },
                        ])),
                    },
                ),
            ]),
        )
        .with_text("Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then you may have this creature become a copy of an artifact or creature card from among those cards until end of turn."),
    )
}
