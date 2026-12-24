use crate::ids::ZEALOT_IL_VEC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zealot il-Vec: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature attacks and isn't blocked, you may have it deal 1 damage to target creature. If you do, prevent all combat damage this creature would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEALOT_IL_VEC,
        "Zealot il-Vec",
        "{2}{W}",
        &["Human", "Rebel"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        // A required target.
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(1),
                    },
                    DamageShield::dealt_by(Objects::This).combat().effect(),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may have it deal 1 damage to target creature. If you do, prevent all combat damage this creature would deal this turn."),
    )
}
