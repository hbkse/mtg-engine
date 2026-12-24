use crate::ids::INNER_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Inner Demon: Enchant creature
// Enchanted creature gets +2/+2, has flying, and is a Demon in addition to its other types.
// When this Aura enters, all non-Demon creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INNER_DEMON,
        "Inner Demon",
        "{2}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Demon".into()],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::when_enters(Effect::pump(
            Objects::Matching(ObjectFilter::creature().not_subtype("Demon")),
            -2,
            -2,
        ))
        .with_text("When this Aura enters, all non-Demon creatures get -2/-2 until end of turn."),
    )
}
