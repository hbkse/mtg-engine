use crate::helpers::*;
use crate::ids::GOLDVEIN_HYDRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Goldvein Hydra: Vigilance, trample, haste
// This creature enters with X +1/+1 counters on it.
// When this creature dies, create a number of tapped Treasure tokens equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDVEIN_HYDRA, "Goldvein Hydra", "{X}{G}", &["Hydra"], 0, 0)
        .with_keywords(&[Vigilance, Trample, Haste])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::when_dies(Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::TREASURE)),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                tapped: true,
                counters: vec![],
                attached_to: None,
            })
            .with_text("When this creature dies, create a number of tapped Treasure tokens equal to its power."),
        )
}
