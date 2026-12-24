use crate::helpers::*;
use crate::ids::THE_OOZE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Ooze: Whenever a creature you control with a +1/+1 counter on it leaves the battlefield, create a Mutagen token for each +1/+1 counter on it. (A Mutagen token is an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// {T}: Exile target card from a graveyard. Create a Mutagen token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_OOZE, "The Ooze", "{2}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(
                    creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                ),
                vec![],
                Effect::CreateTokens {
                    token: Box::new(token("tmt", token_ids::MUTAGEN)),
                    // Rule 603.10a: the counters it had as it left.
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                    player: PlayerRef::Controller,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever a creature you control with a +1/+1 counter on it leaves the battlefield, create a Mutagen token for each +1/+1 counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
                ]),
            )
            .with_text("{T}: Exile target card from a graveyard. Create a Mutagen token."),
        )
}
