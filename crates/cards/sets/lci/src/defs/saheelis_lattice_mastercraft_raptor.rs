use crate::ids::SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Saheeli's Lattice: When this artifact enters, you may discard a card. If you do, draw two cards.
// Craft with one or more Dinosaurs {4}{R} ({4}{R}, Exile this artifact, Exile one or more Dinosaurs you control and/or Dinosaur cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Mastercraft Raptor: Mastercraft Raptor's power is equal to the total power of the exiled cards used to craft it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR,
        "Saheeli's Lattice",
        "{1}{R}",
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(2))),
            otherwise: None,
        })
        .with_text("When this artifact enters, you may discard a card. If you do, draw two cards."),
    )
    // Rule 702.167b: Dinosaur permanents and Dinosaur cards.
    .with_ability(Ability::craft(
        "one or more Dinosaurs",
        ObjectFilter::in_zone(FilterZone::Any).subtype("Dinosaur"),
        craft::at_least(1),
        "{4}{R}",
    ))
    .with_back_face(
        CardDefinition::creature(
            SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR,
            "Mastercraft Raptor",
            "",
            &["Dinosaur"],
            0,
            4,
        )
        .also_type(CardType::Artifact)
        .star_pt(true, false)
        .with_color_indicator(&[Color::Red])
        // Rules 604.3 / 702.167c: a characteristic-defining ability; its
        // toughness is the printed 4.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::used_to_craft_it()),
                    what: Aggregate::TotalPower,
                },
                toughness: Amount::Fixed(4),
            },
        )),
    )
}
