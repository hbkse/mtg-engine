use crate::helpers::*;
use crate::ids::PHYREXIAN_ATLAS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Atlas: {T}: Add one mana of any color.
// Corrupted — Whenever this artifact becomes tapped, each opponent who has three or more poison counters loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_ATLAS, "Phyrexian Atlas", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                // Per opponent (rule 122.1f).
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::poison_counters(PlayerRef::ThatPlayer),
                            n: 3,
                        },
                        lose(1, PlayerRef::ThatPlayer),
                    )),
                },
            )
            .with_text("Corrupted — Whenever this artifact becomes tapped, each opponent who has three or more poison counters loses 1 life."),
        )
}
