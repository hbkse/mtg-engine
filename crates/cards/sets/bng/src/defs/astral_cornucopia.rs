use crate::helpers::*;
use crate::ids::ASTRAL_CORNUCOPIA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Astral Cornucopia: This artifact enters with X charge counters on it.
// {T}: Choose a color. Add one mana of that color for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASTRAL_CORNUCOPIA, "Astral Cornucopia", "{X}{X}{X}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("charge")),
                },
            },
        )))
}
