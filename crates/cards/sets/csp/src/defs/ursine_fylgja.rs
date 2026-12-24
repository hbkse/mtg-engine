use crate::helpers::*;
use crate::ids::URSINE_FYLGJA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ursine Fylgja: This creature enters with four healing counters on it.
// Remove a healing counter from this creature: Prevent the next 1 damage that would be dealt to this creature this turn.
// {2}{W}: Put a healing counter on this creature.
pub fn card() -> CardDefinition {
    let healing = || CounterKind::Named("healing".into());
    CardDefinition::creature(
        URSINE_FYLGJA,
        "Ursine Fylgja",
        "{4}{W}",
        &["Spirit", "Bear"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: healing(),
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: healing(),
                count: 1,
            }],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("Remove a healing counter from this creature: Prevent the next 1 damage that would be dealt to this creature this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            put_counters(Objects::This, healing(), 1),
        )
        .with_text("{2}{W}: Put a healing counter on this creature."),
    )
}
