use crate::helpers::*;
use crate::ids::TRANSMOGRIFYING_LICID;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transmogrifying Licid: {1}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {1} to end this effect.
// Enchanted creature gets +1/+1 and is an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSMOGRIFYING_LICID,
        "Transmogrifying Licid",
        "{3}",
        &["Licid"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::become_aura_until_paid(cost("{1}")),
        )
        .with_text("{1}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {1} to end this effect."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Artifact],
            ..Default::default()
        },
    }))
}
