use crate::ids::PSYCHIC_PAPER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Psychic Paper: As this Equipment becomes attached to a creature, choose a creature card name and a creature type.
// Equipped creature has ward {1}, it can't be blocked, and its name and creature type are the last chosen name and creature type.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PSYCHIC_PAPER, "Psychic Paper", "{2}", "{2}")
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::CreatureCardName,
        ))
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::CreatureType,
        ))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_chosen_name: true,
                set_chosen_type: true,
                ..Default::default()
            },
        }))
}
