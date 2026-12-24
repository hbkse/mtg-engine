use crate::ids::DREAM_FIGHTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dream Fighter: Whenever this creature blocks or becomes blocked by a creature, this creature and that creature phase out. (While they're phased out, they're treated as though they don't exist. Each one phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_FIGHTER,
        "Dream Fighter",
        "{2}{U}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
            ]),
            vec![],
            Effect::seq(vec![
                Effect::phase_out(Objects::This),
                Effect::phase_out(Objects::Triggering),
            ]),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, this creature and that creature phase out."),
    )
}
