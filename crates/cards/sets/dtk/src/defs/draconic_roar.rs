use crate::helpers::*;
use crate::ids::DRACONIC_ROAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Draconic Roar: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// Draconic Roar deals 3 damage to target creature. If you revealed a Dragon card or controlled a Dragon as you cast this spell, Draconic Roar deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRACONIC_ROAR, "Draconic Roar", "{1}{R}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
            ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(3, 0),
                Effect::when(
                    Condition::Any(vec![
                        Condition::AdditionalCostPaid,
                        Condition::WhenCast(Box::new(you_control_one(
                            ObjectFilter::permanent().subtype("Dragon"),
                        ))),
                    ]),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
}
