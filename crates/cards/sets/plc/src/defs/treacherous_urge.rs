use crate::helpers::*;
use crate::ids::TREACHEROUS_URGE;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Treacherous Urge: Target opponent reveals their hand. You may put a creature card from it onto the battlefield under your control. That creature gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TREACHEROUS_URGE, "Treacherous Urge", "{4}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by_target(0),
            )),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // "That creature": only if one was put onto the battlefield.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                Effect::seq(vec![
                    gains_keyword_indefinitely(Objects::named("taken"), Haste),
                    at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
                ]),
            ),
        ]),
    )
}
