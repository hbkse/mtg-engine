use crate::helpers::*;
use crate::ids::ZEKTAR_SHRINE_EXPEDITION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Zektar Shrine Expedition: Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ZEKTAR_SHRINE_EXPEDITION, "Zektar Shrine Expedition", "{1}{R}")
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
                Effect::seq(vec![
                    Effect::create_tokens(token("zen", token_ids::ELEMENTAL_7_1_RED), 1).named("created"),
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of the next end step."),
        )
}
