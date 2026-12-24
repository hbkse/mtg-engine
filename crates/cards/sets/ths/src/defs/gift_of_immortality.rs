use crate::helpers::*;
use crate::ids::GIFT_OF_IMMORTALITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gift of Immortality: Enchant creature
// When enchanted creature dies, return that card to the battlefield under its owner's control. Return this card to the battlefield attached to that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_IMMORTALITY,
        "Gift of Immortality",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: Some(Objects::named("entered")),
                }),
            ]),
        )
        .with_text("When enchanted creature dies, return that card to the battlefield under its owner's control. Return this card to the battlefield attached to that creature at the beginning of the next end step."),
    )
}
