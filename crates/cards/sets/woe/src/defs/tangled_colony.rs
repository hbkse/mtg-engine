use crate::helpers::*;
use crate::ids::TANGLED_COLONY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Tangled Colony: This creature can't block.
// When this creature dies, create X 1/1 black Rat creature tokens with "This token can't block," where X is the amount of damage dealt to it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANGLED_COLONY, "Tangled Colony", "{1}{B}", &["Rat"], 3, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::when_dies(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                Amount::SumEvents {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .object(ObjectFilter::attached_self()),
                    window: Window::ThisTurn,
                },
            ))
            .with_text("When this creature dies, create X 1/1 black Rat creature tokens with \"This token can't block,\" where X is the amount of damage dealt to it this turn."),
        )
}
