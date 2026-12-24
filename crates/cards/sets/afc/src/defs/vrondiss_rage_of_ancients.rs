use crate::helpers::*;
use crate::ids::VRONDISS_RAGE_OF_ANCIENTS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vrondiss, Rage of Ancients: Enrage — Whenever Vrondiss is dealt damage, you may create a 5/4 red and green Dragon Spirit creature token with "When this token deals damage, sacrifice it."
// Whenever you roll one or more dice, you may have Vrondiss deal 1 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRONDISS_RAGE_OF_ANCIENTS,
        "Vrondiss, Rage of Ancients",
        "{3}{R}{G}",
        &["Dragon", "Barbarian"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("afc", token_ids::DRAGON_SPIRIT_5_4_RED_GREEN),
                    1,
                )),
            },
        )
        .with_text("Enrage — Whenever Vrondiss is dealt damage, you may create a 5/4 red and green Dragon Spirit creature token with \"When this token deals damage, sacrifice it.\""),
    )
    // Rules 706, 603.2c.
    .with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Itself,
                    amount: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever you roll one or more dice, you may have Vrondiss deal 1 damage to itself."),
    )
}
