use crate::ids::ECHOES_OF_ETERNITY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Echoes of Eternity: If a triggered ability of a colorless spell you control or another colorless permanent you control triggers, that ability triggers an additional time.
// Whenever you cast a colorless spell, copy it. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ECHOES_OF_ETERNITY, "Echoes of Eternity", "{3}{C}{C}{C}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        // Rule 603.2d.
        .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::spell().colorless().you_control(),
                ObjectFilter::permanent().colorless().you_control().other(),
            ]),
            cause: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().colorless()),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("Whenever you cast a colorless spell, copy it. You may choose new targets for the copy."),
        )
}
