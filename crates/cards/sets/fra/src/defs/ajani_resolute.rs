use crate::helpers::*;
use crate::ids::AJANI_RESOLUTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Ajani Resolute: Whenever you gain life, put a loyalty counter on Ajani.
// 0: You gain 1 life.
// −4: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with "Whenever you gain life, put a +1/+1 counter on this token."
// −10: You get an emblem with "Creatures you control get +2/+2."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(AJANI_RESOLUTE, "Ajani Resolute", "{1}{W}", "Ajani", 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::Loyalty,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you gain life, put a loyalty counter on Ajani."),
        )
        .with_ability(
            Ability::loyalty(0, vec![], Effect::gain_life(1)).with_text("0: You gain 1 life."),
        )
        .with_ability(
            Ability::loyalty(
                -4,
                vec![],
                Effect::create_tokens(
                    token("fra", token_ids::AJANIS_PRIDEMATE),
                    1,
                ),
            )
            .with_text("−4: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with \"Whenever you gain life, put a +1/+1 counter on this token.\""),
        )
        .with_ability(
            Ability::loyalty(
                -10,
                vec![],
                Effect::CreateEmblem {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    abilities: vec![Ability::anthem(creatures_you_control(), 2, 2)],
                },
            )
            .with_text("−10: You get an emblem with \"Creatures you control get +2/+2.\""),
        )
}
