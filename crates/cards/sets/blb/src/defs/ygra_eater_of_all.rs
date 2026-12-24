use crate::helpers::*;
use crate::ids::YGRA_EATER_OF_ALL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Objects, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ygra, Eater of All: Ward—Sacrifice a Food.
// Other creatures are Food artifacts in addition to their other types and have "{2}, {T}, Sacrifice this permanent: You gain 3 life."
// Whenever a Food is put into a graveyard from the battlefield, put two +1/+1 counters on Ygra.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YGRA_EATER_OF_ALL,
        "Ygra, Eater of All",
        "{3}{B}{G}",
        &["Elemental", "Cat"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        // The payer sacrifices a Food they control: the cost keeps only the
        // payer's own permanents, so the filter must not say "you control"
        // (that would be the ward's controller).
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::permanent().subtype("Food"),
        },
        "Sacrifice a Food.",
    ))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature().other(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Artifact],
            add_subtypes: vec!["Food".into()],
            add_abilities: vec![food_ability("permanent")],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().subtype("Food"),
                FilterZone::Battlefield,
            ),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Whenever a Food is put into a graveyard from the battlefield, put two +1/+1 counters on Ygra."),
    )
}
