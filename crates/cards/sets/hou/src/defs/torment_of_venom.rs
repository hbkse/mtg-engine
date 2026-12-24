use crate::helpers::*;
use crate::ids::TORMENT_OF_VENOM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Torment of Venom: Put three -1/-1 counters on target creature. Its controller loses 3 life unless they sacrifice another nonland permanent of their choice or discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TORMENT_OF_VENOM, "Torment of Venom", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 3),
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent().other_than_target(0),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::ControllerOfTarget(0)))),
            },
        ]),
    )
}
