use crate::helpers::*;
use crate::ids::PROFIT_LOSS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Profit // Loss
// Profit ({1}{W}, Instant): Creatures you control get +1/+1 until end of turn.
// Loss ({2}{B}, Instant): Creatures your opponents control get -1/-1 until end of turn.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = PROFIT_LOSS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Profit", "{1}{W}").spell(vec![], pump_team(1, 1)),
        CardDefinition::instant(id, "Loss", "{2}{B}")
            .spell(
                vec![],
                Effect::Pump {
                    what: Objects::Matching(opponents_creatures()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
