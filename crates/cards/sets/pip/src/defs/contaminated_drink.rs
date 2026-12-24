use crate::ids::CONTAMINATED_DRINK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Contaminated Drink: Draw X cards, then you get half X rad counters, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTAMINATED_DRINK, "Contaminated Drink", "{X}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
            Effect::rad_counters(
                PlayerRef::Controller,
                Amount::Half {
                    of: Box::new(Amount::X),
                    round_up: true,
                },
            ),
        ]),
    )
}
