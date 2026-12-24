use crate::helpers::*;
use crate::ids::AZORIUS_HERALD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Azorius Herald: This creature can't be blocked.
// When this creature enters, you gain 4 life.
// When this creature enters, sacrifice it unless {U} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_HERALD,
        "Azorius Herald",
        "{2}{W}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(spent(ManaType::Blue))),
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ))
        .with_text("When this creature enters, sacrifice it unless {U} was spent to cast it."),
    )
}
