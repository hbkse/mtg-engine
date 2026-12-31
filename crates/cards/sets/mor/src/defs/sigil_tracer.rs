use crate::helpers::*;
use crate::ids::SIGIL_TRACER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sigil Tracer: {1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGIL_TRACER,
        "Sigil Tracer",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{U}"),
                // Rule 302.6: no {T} symbol, so summoning sickness doesn't apply.
                Cost::tap_matching(ObjectFilter::permanent()
                        .subtype("Wizard")
                        .you_control()
                        .tapped(false), 2),
            ],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::copy_spell(0),
        )
        .with_text("{1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may choose new targets for the copy."),
    )
}
