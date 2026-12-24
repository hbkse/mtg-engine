use crate::ids::GIGANTOPLASM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Gigantoplasm: You may have this creature enter as a copy of any creature on the battlefield, except it has "{X}: This creature has base power and toughness X/X."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGANTOPLASM,
        "Gigantoplasm",
        "{3}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            // Rule 107.3j: the X in the gained ability is the one
            // its own cost defines.
            add_abilities: vec![
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
                    vec![],
                    Effect::set_base_power_toughness(Objects::This, Amount::X, Amount::X, false),
                )
                .with_text("{X}: This creature has base power and toughness X/X."),
            ],
            ..Default::default()
        },
        then: None,
    }))
}
