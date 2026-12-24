use crate::helpers::*;
use crate::ids::RIMEFEATHER_OWL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimefeather Owl: Flying
// Rimefeather Owl's power and toughness are each equal to the number of snow permanents on the battlefield.
// {1}{S}: Put an ice counter on target permanent.
// Permanents with ice counters on them are snow.
pub fn card() -> CardDefinition {
    let ice = || CounterKind::Named("ice".into());
    let snow = || count(ObjectFilter::permanent().supertype(Supertype::Snow));
    CardDefinition::creature(
        RIMEFEATHER_OWL,
        "Rimefeather Owl",
        "{5}{U}{U}",
        &["Bird"],
        0,
        0,
    )
    .with_supertype(Supertype::Snow)
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: snow(),
            toughness: snow(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{S}")],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            put_counters(Objects::Target(0), ice(), 1),
        )
        .with_text("{1}{S}: Put an ice counter on target permanent."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent().with_counter(ice()),
        changes: CharacteristicChanges {
            add_supertypes: vec![Supertype::Snow],
            ..Default::default()
        },
    }))
}
