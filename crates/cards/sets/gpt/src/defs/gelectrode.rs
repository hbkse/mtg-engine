use crate::helpers::*;
use crate::ids::GELECTRODE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gelectrode: {T}: This creature deals 1 damage to any target.
// Whenever you cast an instant or sorcery spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GELECTRODE, "Gelectrode", "{1}{U}{R}", &["Weird"], 0, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, instant_or_sorcery_spell()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::This)),
                },
            )
            .with_text(
                "Whenever you cast an instant or sorcery spell, you may untap this creature.",
            ),
        )
}
