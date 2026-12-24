use crate::ids::VAMPIRIC_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vampiric Sliver: All Sliver creatures have "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(VAMPIRIC_SLIVER, "Vampiric Sliver", "{3}{B}", &["Sliver"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            // Every player's Sliver creatures.
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(
                Ability::triggered(
                    Trigger::dies(ObjectFilter::creature().damaged_by_source()),
                    vec![],
                    Effect::plus_one_counters_on_self(1),
                )
                .with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
            ),
        }))
}
