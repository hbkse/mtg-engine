use crate::ids::TRUEFIRE_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Truefire Captain: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Whenever this creature is dealt damage, it deals that much damage to target player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUEFIRE_CAPTAIN,
        "Truefire Captain",
        "{R}{R}{W}{W}",
        &["Human", "Knight"],
        4,
        3,
    )
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Target(0)),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever this creature is dealt damage, it deals that much damage to target player.",
        ),
    )
}
