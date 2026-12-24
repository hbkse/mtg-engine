use crate::helpers::*;
use crate::ids::FOUL_RENEWAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Foul Renewal: Return target creature card from your graveyard to your hand. Target creature gets -X/-X until end of turn, where X is the toughness of the card returned this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOUL_RENEWAL, "Foul Renewal", "{3}{B}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            TargetSpec::creature(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::Pump {
                what: Objects::Target(1),
                power: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    }),
                    -1,
                ),
                toughness: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    }),
                    -1,
                ),
            },
        ]),
    )
}
