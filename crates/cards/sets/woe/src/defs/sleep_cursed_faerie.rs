use crate::helpers::*;
use crate::ids::SLEEP_CURSED_FAERIE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sleep-Cursed Faerie: Flying, ward {2}
// This creature enters tapped with three stun counters on it. (If it would become untapped, remove a stun counter from it instead.)
// {1}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLEEP_CURSED_FAERIE,
        "Sleep-Cursed Faerie",
        "{U}",
        &["Faerie", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: stun(),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{1}{U}: Untap this creature."),
    )
}
