use crate::helpers::*;
use crate::ids::KHALNI_HEART_EXPEDITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Khalni Heart Expedition: Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KHALNI_HEART_EXPEDITION, "Khalni Heart Expedition", "{1}{G}")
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
                search_basic_lands(2, CardDestination::BattlefieldTapped),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."),
        )
}
