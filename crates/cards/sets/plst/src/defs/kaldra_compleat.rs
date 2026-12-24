use crate::helpers::*;
use crate::ids::KALDRA_COMPLEAT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kaldra Compleat: Living weapon
// Indestructible
// Equipped creature gets +5/+5 and has first strike, trample, indestructible, haste, and "Whenever this creature deals combat damage to a creature, exile that creature."
// Equip {7}
pub fn card() -> CardDefinition {
    let equipped = ObjectFilter::attached;
    CardDefinition::artifact(KALDRA_COMPLEAT, "Kaldra Compleat", "{7}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::anthem(equipped(), 5, 5))
        .with_ability(Ability::grant(equipped(), Keyword::FirstStrike))
        .with_ability(Ability::grant(equipped(), Keyword::Trample))
        .with_ability(Ability::grant(equipped(), Keyword::Indestructible))
        .with_ability(Ability::grant(equipped(), Keyword::Haste))
        .with_ability(have(
            equipped(),
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::exile(Objects::Triggering),
            )
            .with_text(
                "Whenever this creature deals combat damage to a creature, exile that creature.",
            ),
        ))
        .with_ability(Ability::equip("{7}"))
}
