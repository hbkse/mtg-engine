use crate::helpers::*;
use crate::ids::INTREPID_PALEONTOLOGIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intrepid Paleontologist: {T}: Add one mana of any color.
// {2}: Exile target card from a graveyard.
// You may cast Dinosaur creature spells from among cards you own exiled with this creature. If you cast a spell this way, that creature enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_PALEONTOLOGIST,
        "Intrepid Paleontologist",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{2}: Exile target card from a graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile()
            .exiled_with_source()
            .you_own()
            .subtype("Dinosaur")
            .with_type(CardType::Creature),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // Rule 122.1h: the finality counter, put on as the creature enters.
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::finality(),
            count: 1.into(),
            condition: None,
        })),
    )))
}
