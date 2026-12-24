use crate::helpers::*;
use crate::ids::SUNSPRING_EXPEDITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sunspring Expedition: Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: You gain 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUNSPRING_EXPEDITION, "Sunspring Expedition", "{W}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 3,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::gain_life(8),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: You gain 8 life."),
        )
}
