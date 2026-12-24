use crate::helpers::*;
use crate::ids::DRAGON_MASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dragon Mask: {3}, {T}: Target creature you control gets +2/+2 until end of turn. Return it to its owner's hand at the beginning of the next end step. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGON_MASK, "Dragon Mask", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                // The delayed trigger carries the target: a creature that
                // left the battlefield is a new object and isn't returned
                // (rule 400.7).
                at_next_end_step(Effect::ReturnToHand(Objects::Target(0))),
            ]),
        )
        .with_text("{3}, {T}: Target creature you control gets +2/+2 until end of turn. Return it to its owner's hand at the beginning of the next end step. (Return it only if it's on the battlefield.)"),
    )
}
