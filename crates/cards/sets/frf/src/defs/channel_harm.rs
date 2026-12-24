use crate::ids::CHANNEL_HARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Channel Harm: Prevent all damage that would be dealt to you and permanents you control this turn by sources you don't control. If damage is prevented this way, you may have Channel Harm deal that much damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANNEL_HARM, "Channel Harm", "{5}{W}").spell(
        // Rulings: the creature is chosen as it's cast.
        vec![TargetSpec::creature()],
        // Rules 615.1a / 615.9: one shield for you and your permanents,
        // from sources you don't control as the damage would be dealt.
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(ObjectFilter::permanent().you_control()),
        ]))
        .from_sources(ObjectFilter::permanent().with(Predicate::Not(Box::new(
            Predicate::Controller(ControllerFilter::You),
        ))))
        // Rules 615.5 / 608.2c: right after each damage event it prevents,
        // its controller may have it (not the original source) deal that
        // much noncombat damage to the target.
        .then(Effect::Optional {
            effect: Box::new(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            }),
        })
        .effect(),
    )
}
