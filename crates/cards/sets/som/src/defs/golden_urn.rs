use crate::helpers::*;
use crate::ids::GOLDEN_URN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Golden Urn: At the beginning of your upkeep, you may put a charge counter on this artifact.
// {T}, Sacrifice this artifact: You gain life equal to the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLDEN_URN, "Golden Urn", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("charge"), 1)),
                },
            )
            .with_text("At the beginning of your upkeep, you may put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 608.2h: the counters as it last existed.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            )
            .with_text("{T}, Sacrifice this artifact: You gain life equal to the number of charge counters on this artifact."),
        )
}
