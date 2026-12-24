use crate::helpers::*;
use crate::ids::DARKSTEEL_JUGGERNAUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Darksteel Juggernaut: Indestructible
// Darksteel Juggernaut's power and toughness are each equal to the number of artifacts you control.
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSTEEL_JUGGERNAUT,
        "Darksteel Juggernaut",
        "{5}",
        &["Juggernaut"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, true)
    .with_keywords(&[Keyword::Indestructible])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: artifacts_you_control(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
