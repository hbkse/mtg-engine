use crate::helpers::*;
use crate::ids::ENDLESS_EVIL;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Endless Evil: Enchant creature you control
// At the beginning of your upkeep, create a token that's a copy of enchanted creature, except the token is 1/1.
// When enchanted creature dies, if that creature was a Horror, return this card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ENDLESS_EVIL, "Endless Evil", "{2}{U}", creatures_you_control())
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                token_copy(
                    Objects::Attached,
                    CopyExceptions {
                        power_toughness: Some((1, 1)),
                        ..Default::default()
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, create a token that's a copy of enchanted creature, except the token is 1/1."),
        )
        .with_ability(
            // Rules 603.4 / 603.10a: "was", as it last existed.
            Ability::triggered_if(
                Trigger::dies(ObjectFilter::attached()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Horror"),
                },
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When enchanted creature dies, if that creature was a Horror, return this card to its owner's hand."),
        )
}
