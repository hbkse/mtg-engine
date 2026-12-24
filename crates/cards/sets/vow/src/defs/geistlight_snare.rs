use crate::helpers::*;
use crate::ids::GEISTLIGHT_SNARE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geistlight Snare: This spell costs {1} less to cast if you control a Spirit. It also costs {1} less to cast if you control an enchantment.
// Counter target spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GEISTLIGHT_SNARE, "Geistlight Snare", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Spirit").you_control(),
            )),
        })
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )),
        })
        .spell(
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Counter {
                    target: Objects::Target(0),
                    exile_instead: None,
                })),
            },
        )
}
