use crate::helpers::*;
use crate::ids::DRAGONS_RAGE_CHANNELER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dragon's Rage Channeler: Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// Delirium — As long as there are four or more card types among cards in your graveyard, this creature gets +2/+2, has flying, and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONS_RAGE_CHANNELER,
        "Dragon's Rage Channeler",
        "{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever you cast a noncreature spell, surveil 1."),
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ))
}
