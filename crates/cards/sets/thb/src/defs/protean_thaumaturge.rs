use crate::helpers::*;
use crate::ids::PROTEAN_THAUMATURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protean Thaumaturge: Constellation — Whenever an enchantment you control enters, you may have this creature become a copy of another target creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTEAN_THAUMATURGE,
        "Protean Thaumaturge",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: Default::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("Constellation — Whenever an enchantment you control enters, you may have this creature become a copy of another target creature, except it has this ability."),
    )
}
