use crate::ids::WOLVERINE_FIERCE_FIGHTER;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wolverine, Fierce Fighter: Haste
// When Wolverine enters, he fights up to one other target creature.
// If damage would be dealt to Wolverine, instead that damage is dealt, but all other damage already dealt to him is healed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLVERINE_FIERCE_FIGHTER,
        "Wolverine, Fierce Fighter",
        "{2}{R}{G}",
        &["Mutant", "Berserker", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("When Wolverine enters, he fights up to one other target creature."),
    )
    // Rule 614.1a: the damage is dealt as it would be, and the damage
    // already marked on him is removed as it is.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
        },
        instead: Instead::EffectThenEvent(Box::new(Effect::RemoveMarkedDamage(Objects::This))),
    }))
}
