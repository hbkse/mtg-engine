use crate::ids::BLAZING_SUNSTEEL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blazing Sunsteel: Equipped creature gets +1/+0 for each opponent you have.
// Whenever equipped creature is dealt damage, it deals that much damage to any target.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLAZING_SUNSTEEL, "Blazing Sunsteel", "{1}{R}", "{4}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            // Ruling: the Equipment is the ability's source, the creature
            // that was dealt the damage the source of the damage.
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached()),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever equipped creature is dealt damage, it deals that much damage to any target."),
        )
}
