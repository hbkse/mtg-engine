use crate::helpers::*;
use crate::ids::CHANDRAS_DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Chandra's Defeat: Chandra's Defeat deals 5 damage to target red creature or red planeswalker. If that permanent is a Chandra planeswalker, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANDRAS_DEFEAT, "Chandra's Defeat", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Planeswalker])
                .color(Color::Red),
        )],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(5),
            },
            // Rule 608.2h: judged as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: planeswalker().subtype("Chandra"),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            ),
        ]),
    )
}
