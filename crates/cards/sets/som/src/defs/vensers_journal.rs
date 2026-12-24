use crate::helpers::*;
use crate::ids::VENSERS_JOURNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Venser's Journal: You have no maximum hand size.
// At the beginning of your upkeep, you gain 1 life for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VENSERS_JOURNAL, "Venser's Journal", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::card_in_hand().you_control()),
                },
            )
            .with_text(
                "At the beginning of your upkeep, you gain 1 life for each card in your hand.",
            ),
        )
}
