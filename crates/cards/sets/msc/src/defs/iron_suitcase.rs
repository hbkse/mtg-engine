use crate::helpers::*;
use crate::ids::IRON_SUITCASE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Iron Suitcase: When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {3}: This artifact becomes a 3/3 Construct artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IRON_SUITCASE, "Iron Suitcase", "{1}")
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this artifact enters, scry 2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(strings(&["Construct"])),
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Flying)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}: This artifact becomes a 3/3 Construct artifact creature with flying until end of turn."),
        )
}
