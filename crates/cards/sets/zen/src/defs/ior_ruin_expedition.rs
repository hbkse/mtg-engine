use crate::helpers::*;
use crate::ids::IOR_RUIN_EXPEDITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ior Ruin Expedition: Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IOR_RUIN_EXPEDITION, "Ior Ruin Expedition", "{1}{U}")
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
                Effect::draw(2),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: Draw two cards."),
        )
}
