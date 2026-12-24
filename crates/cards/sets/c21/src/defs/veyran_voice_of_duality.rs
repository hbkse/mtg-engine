use crate::helpers::*;
use crate::ids::VEYRAN_VOICE_OF_DUALITY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
// Veyran, Voice of Duality: Magecraft — Whenever you cast or copy an instant or sorcery spell, Veyran gets +1/+1 until end of turn.
// If you casting or copying an instant or sorcery spell causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    // Rule 603.2d: one spell is cast or copied, never both, so an ability
    // triggers one additional time.
    let additional_time = |cause| {
        Ability::Static(StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            cause,
        ))
    };
    CardDefinition::creature(VEYRAN_VOICE_OF_DUALITY, "Veyran, Voice of Duality", "{1}{U}{R}", &["Efreet", "Wizard"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(magecraft(), vec![], Effect::pump_self(1, 1)).with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, Veyran gets +1/+1 until end of turn."),
        )
        .with_ability(additional_time(EventFilter::cast(
            Who::You,
            instant_or_sorcery_spell(),
        )))
        .with_ability(additional_time(EventFilter::copied(
            Who::You,
            instant_or_sorcery_spell(),
        )))
}
