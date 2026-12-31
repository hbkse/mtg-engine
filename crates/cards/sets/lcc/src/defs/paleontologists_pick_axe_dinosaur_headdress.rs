use crate::helpers::*;
use crate::ids::PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Paleontologist's Pick-Axe: Whenever equipped creature attacks, draw a card, then discard a card.
// Equip {1}
// Craft with one or more creatures {5} ({5}, Exile this artifact, Exile one or more creatures you control and/or creature cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Dinosaur Headdress: When this Equipment enters, attach it to target creature you control.
// As this Equipment becomes attached to a creature, choose an exiled creature card used to craft this Equipment.
// Equipped creature is a copy of the last chosen card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS,
        "Paleontologist's Pick-Axe",
        "{2}",
        "{1}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("Whenever equipped creature attacks, draw a card, then discard a card."),
    )
    .with_ability(Ability::craft(
        "one or more creatures",
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        craft::at_least(1),
        "{5}",
    ))
    .with_back_face(
        CardDefinition::equipment(
            PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS,
            "Dinosaur Headdress",
            "",
            "{2}",
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::Static(
            StaticAbility::AsBecomesAttachedChooseObject {
                filter: ObjectFilter::used_to_craft_it().with_type(CardType::Creature),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::AttachedIsCopyOfChosen)),
    )
}
