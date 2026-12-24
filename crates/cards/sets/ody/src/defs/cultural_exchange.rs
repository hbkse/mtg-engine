use crate::helpers::*;
use crate::ids::CULTURAL_EXCHANGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cultural Exchange: Choose any number of creatures target player controls. Choose the same number of creatures another target player controls. Those players exchange control of those creatures. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    let theirs = |n: usize| ObjectFilter::creature().controlled_by_target(n);
    CardDefinition::sorcery(CULTURAL_EXCHANGE, "Cultural Exchange", "{4}{U}{U}")
        // Rule 608.2d: the creatures are chosen as it resolves, no more of the
        // first player's than the second can match.
        .spell(
            vec![TargetSpec::player(), TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: theirs(0),
                    count: Amount::Min(vec![count(theirs(0)), count(theirs(1))]),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("first"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: theirs(1),
                    count: Amount::named("first"),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("second"),
                Effect::ExchangeControl {
                    a: Objects::named("first"),
                    b: Objects::named("second"),
                },
            ]),
        )
}
