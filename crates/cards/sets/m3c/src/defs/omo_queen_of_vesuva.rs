use crate::helpers::*;
use crate::ids::OMO_QUEEN_OF_VESUVA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::subtypes::LAND_TYPES;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Omo, Queen of Vesuva: Whenever Omo enters or attacks, put an everything counter on each of up to one target land and up to one target creature.
// Each land with an everything counter on it is every land type in addition to its other types.
// Each nonland creature with an everything counter on it is every creature type.
pub fn card() -> CardDefinition {
    let marked = || ObjectFilter::permanent().with(Predicate::Counter(named("everything")));
    CardDefinition::creature(
        OMO_QUEEN_OF_VESUVA,
        "Omo, Queen of Vesuva",
        "{2}{G/U}",
        &["Shapeshifter", "Noble"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).optional(),
                // Rule 115.3: "target" again, so a land creature may be both.
                TargetSpec::creature().optional().separate_word(),
            ],
            put_counters(Objects::EachTarget, named("everything"), 1),
        )
        .with_text("Whenever Omo enters or attacks, put an everything counter on each of up to one target land and up to one target creature."),
    )
    // Rule 205.3i: every land type, basic or not; 305.6: the basic ones
    // come with their mana abilities.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: marked().with_type(CardType::Land),
        changes: CharacteristicChanges {
            add_subtypes: strings(LAND_TYPES),
            ..Default::default()
        },
    }))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: marked()
            .with_type(CardType::Creature)
            .not_type(CardType::Land),
        changes: CharacteristicChanges {
            all_creature_types: true,
            ..Default::default()
        },
    }))
}
