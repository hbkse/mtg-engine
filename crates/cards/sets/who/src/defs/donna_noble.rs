use crate::ids::DONNA_NOBLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Donna Noble: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// Whenever Donna Noble or a creature it's paired with is dealt damage, Donna Noble deals that much damage to target opponent.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DONNA_NOBLE, "Donna Noble", "{3}{R}", &["Human"], 2, 4)
        .legendary()
        .soulbond()
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::this_and_its_pair()),
                vec![TargetSpec::opponent()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever Donna Noble or a creature it's paired with is dealt damage, Donna Noble deals that much damage to target opponent."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
