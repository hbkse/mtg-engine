use crate::ids::HULKING_METAMORPH;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hulking Metamorph: Prototype {2}{U}{U} — 3/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// You may have this creature enter as a copy of an artifact or creature you control, except it's an artifact creature in addition to its other types, and its power and toughness are equal to this creature's power and toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULKING_METAMORPH,
        "Hulking Metamorph",
        "{9}",
        &["Shapeshifter"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{U}{U}", 3, 3)
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::permanent()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .you_control(),
        // Rules 707.9b / 719.3b: its own power and toughness, 3/3 if it was
        // cast prototyped.
        except: CopyExceptions {
            add_types: vec![CardType::Artifact, CardType::Creature],
            own_power_toughness: true,
            ..Default::default()
        },
        then: None,
    }))
}
