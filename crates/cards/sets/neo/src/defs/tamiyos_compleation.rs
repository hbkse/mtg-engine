use crate::helpers::*;
use crate::ids::TAMIYOS_COMPLEATION;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tamiyo's Compleation: Flash
// Enchant artifact, creature, or planeswalker
// When this Aura enters, tap enchanted permanent. If it's an Equipment, unattach it.
// Enchanted permanent loses all abilities and doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TAMIYOS_COMPLEATION,
        "Tamiyo's Compleation",
        "{3}{U}",
        ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Planeswalker,
        ]),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Attached),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Attached,
                        filter: ObjectFilter::permanent().subtype("Equipment"),
                    },
                    Effect::Unattach(Objects::Attached),
                ),
            ]),
        )
        .with_text(
            "When this Aura enters, tap enchanted permanent. If it's an Equipment, unattach it.",
        ),
    )
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
