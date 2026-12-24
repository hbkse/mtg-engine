use crate::helpers::*;
use crate::ids::BRASS_INFINISCOPE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Brass Infiniscope: {T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost this turn, you draw a card and gain half X life, rounded down.
pub fn card() -> CardDefinition {
    // Rule 605.1a: a mana ability, which also makes a delayed trigger (603.7a).
    CardDefinition::artifact(BRASS_INFINISCOPE, "Brass Infiniscope", "{4}").with_ability(
        mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Colorless,
                    ManaType::Colorless,
                ])),
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(ObjectFilter::spell().x_in_mana_cost()),
                    effect: Box::new(Effect::seq(vec![
                        Effect::draw(1),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Half {
                                of: Box::new(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::ValueOfX,
                                }),
                                round_up: false,
                            },
                        },
                    ])),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        ),
    )
}
