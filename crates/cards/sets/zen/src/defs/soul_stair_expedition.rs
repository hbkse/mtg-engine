use crate::helpers::*;
use crate::ids::SOUL_STAIR_EXPEDITION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soul Stair Expedition: Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOUL_STAIR_EXPEDITION, "Soul Stair Expedition", "{B}")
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
                vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: Return up to two target creature cards from your graveyard to your hand."),
        )
}
