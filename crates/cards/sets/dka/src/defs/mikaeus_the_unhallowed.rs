use crate::helpers::*;
use crate::ids::MIKAEUS_THE_UNHALLOWED;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mikaeus, the Unhallowed: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever a Human deals damage to you, destroy it.
// Other non-Human creatures you control get +1/+1 and have undying. (When a creature with undying dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIKAEUS_THE_UNHALLOWED,
        "Mikaeus, the Unhallowed",
        "{3}{B}{B}{B}",
        &["Zombie", "Cleric"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Human"),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever a Human deals damage to you, destroy it."),
    )
    .with_ability(Ability::anthem(
        creatures_you_control().other().not_subtype("Human"),
        1,
        1,
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other().not_subtype("Human"),
        ability: Box::new(Ability::undying()),
    }))
}
