use crate::ids::ARROGANT_BLOODLORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Arrogant Bloodlord: Whenever this creature blocks or becomes blocked by a creature with power 1 or less, destroy this creature at end of combat.
pub fn card() -> CardDefinition {
    let small = || ObjectFilter::creature().max_power(1);
    CardDefinition::creature(
        ARROGANT_BLOODLORD,
        "Arrogant Bloodlord",
        "{1}{B}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .with_ability(
        // Rules 509.3b / 509.3d: once for each such creature; the power is
        // judged as it blocks or becomes blocked (ruling).
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(small()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(small()),
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::This)),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature with power 1 or less, destroy this creature at end of combat."),
    )
}
