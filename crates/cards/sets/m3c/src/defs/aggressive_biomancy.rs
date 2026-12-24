use crate::helpers::*;
use crate::ids::AGGRESSIVE_BIOMANCY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aggressive Biomancy: Create X tokens that are copies of target creature you control, except they have "When this token enters, it fights up to one target creature you don't control."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGGRESSIVE_BIOMANCY, "Aggressive Biomancy", "{X}{X}{G}{U}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::X,
            // Rule 707.9a: part of each token's copiable values.
            extra: vec![
                Ability::triggered(
                    Trigger::this_enters(),
                    vec![TargetSpec::object(opponents_creature()).optional()],
                    Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                )
                .with_text("When this token enters, it fights up to one target creature you don't control."),
            ],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
 attached_to: None,
},
    )
}
