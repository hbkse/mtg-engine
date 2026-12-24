use crate::helpers::*;
use crate::ids::SHADOW_PUPPETEERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Shadow Puppeteers: Flying, ward {2}
// When this creature enters, create two 1/1 black Faerie Rogue creature tokens with flying.
// Whenever a creature you control with flying attacks, you may have it become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of turn.
pub fn card() -> CardDefinition {
    let becomes = |changes| Effect::Continuous {
        what: Objects::Triggering,
        kind: ContinuousEffectKind::Characteristics(changes),
        until_end_of_turn: true,
    };
    CardDefinition::creature(
        SHADOW_PUPPETEERS,
        "Shadow Puppeteers",
        "{6}{U}",
        &["Faerie", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("woc", token_ids::FAERIE_ROGUE_1_1_BLACK),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 black Faerie Rogue creature tokens with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().with_keyword(Flying)),
            vec![],
            Effect::Optional {
                // Ruling: if it's no longer a creature, it only becomes red.
                effect: Box::new(Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::creature(),
                    },
                    becomes(CharacteristicChanges {
                        add_colors: vec![Color::Red],
                        add_subtypes: strings(&["Dragon"]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                    becomes(CharacteristicChanges {
                        add_colors: vec![Color::Red],
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("Whenever a creature you control with flying attacks, you may have it become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of turn."),
    )
}
