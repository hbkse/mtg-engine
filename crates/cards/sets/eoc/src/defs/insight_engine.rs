use crate::helpers::*;
use crate::ids::INSIGHT_ENGINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Insight Engine: {2}, {T}: Put a charge counter on this artifact, then draw a card for each charge counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSIGHT_ENGINE, "Insight Engine", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("charge"), 1),
                // Rule 608.2h: as it last existed, if it's gone.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            ]),
        )
        .with_text("{2}, {T}: Put a charge counter on this artifact, then draw a card for each charge counter on it."),
    )
}
