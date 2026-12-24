use crate::ids::THROWING_KNIFE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Throwing Knife: Equipped creature gets +2/+0.
// Whenever equipped creature attacks, you may sacrifice this Equipment. If you do, this Equipment deals 2 damage to any target.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THROWING_KNIFE, "Throwing Knife", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::any_target()],
                // Rule 608.2h: it deals the damage by its last known
                // information once sacrificed.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(2),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever equipped creature attacks, you may sacrifice this Equipment. If you do, this Equipment deals 2 damage to any target."),
        )
}
