use crate::helpers::*;
use crate::ids::NIKO_ARIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Niko Aris: When Niko Aris enters, create X Shard tokens. (They're enchantments with "{2}, Sacrifice this token: Scry 1, then draw a card.")
// +1: Up to one target creature you control can't be blocked this turn. Whenever that creature deals damage this turn, return it to its owner's hand.
// −1: Niko Aris deals 2 damage to target tapped creature for each card you've drawn this turn.
// −1: Create a Shard token.
pub fn card() -> CardDefinition {
    let shard = || token("khm", token_ids::SHARD);
    let that_creature = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::planeswalker(NIKO_ARIS, "Niko Aris", "{X}{W}{U}{U}", "Niko", 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                shard(),
                Amount::X,
            ))
            .with_text("When Niko Aris enters, create X Shard tokens."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().you_control().optional()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                            EventFilter::new(mtg_engine_core::event::EventKind::SourceDealtDamage)
                                .source(that_creature()),
                        ))),
                        Effect::ReturnToHand(Objects::Target(0)),
                    ),
                ]),
            )
            .with_text("+1: Up to one target creature you control can't be blocked this turn. Whenever that creature deals damage this turn, return it to its owner's hand."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(
                        Box::new(Amount::count_this_turn(EventFilter::drew(
                            mtg_engine_core::ability::Who::You,
                        ))),
                        2,
                    ),
                },
            )
            .with_text("−1: Niko Aris deals 2 damage to target tapped creature for each card you've drawn this turn."),
        )
        .with_ability(
            Ability::loyalty(-1, vec![], Effect::create_tokens(shard(), 1))
                .with_text("−1: Create a Shard token."),
        )
}
