use crate::ids::EYE_OF_NIDHOGG;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eye of Nidhogg: Enchant creature
// Enchanted creature is a black Dragon with base power and toughness 4/2, has flying and deathtouch, and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// When Eye of Nidhogg is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(EYE_OF_NIDHOGG, "Eye of Nidhogg", "{2}{B}", ObjectFilter::creature())
        .legendary()
        // Rules 105.3 / 205.1a: its colors and creature types are replaced.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                set_subtypes: Some(vec!["Dragon".into()]),
                set_base_pt: Some((4, 2)),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Flying),
                    Ability::Keyword(Keyword::Deathtouch),
                ],
                ..Default::default()
            },
        }))
        // Rule 701.15b: not an ability it has.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::Goaded,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When Eye of Nidhogg is put into a graveyard from the battlefield, return it to its owner's hand."),
        )
}
