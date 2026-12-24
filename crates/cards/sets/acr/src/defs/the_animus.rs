use crate::helpers::*;
use crate::ids::THE_ANIMUS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Animus: At the beginning of your end step, exile up to one target legendary creature card from a graveyard with a memory counter on it.
// {T}: Until your next turn, target legendary creature you control becomes a copy of target creature card in exile with a memory counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ANIMUS, "The Animus", "{2}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .supertype(Supertype::Legendary),
                    )
                    .optional(),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    put_counters(Objects::named("exiled"), named("memory"), 1),
                ]),
            )
            .with_text("At the beginning of your end step, exile up to one target legendary creature card from a graveyard with a memory counter on it."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![
                    TargetSpec::object(creatures_you_control().supertype(Supertype::Legendary)),
                    TargetSpec::object(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .with_counter(named("memory")),
                    ),
                ],
                Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                    what: Objects::Target(0),
                    of: Objects::Target(1),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                })),
            )
            .with_text("{T}: Until your next turn, target legendary creature you control becomes a copy of target creature card in exile with a memory counter on it. Activate only as a sorcery."),
        )
}
