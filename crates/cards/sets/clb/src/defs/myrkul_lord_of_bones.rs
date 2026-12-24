use crate::helpers::*;
use crate::ids::MYRKUL_LORD_OF_BONES;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Myrkul, Lord of Bones: As long as your life total is less than or equal to half your starting life total, Myrkul has indestructible.
// Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that card, except it's an enchantment and loses all other card types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYRKUL_LORD_OF_BONES, "Myrkul, Lord of Bones", "{4}{W}{B}{G}", &["God"], 7, 5)
        .legendary()
        .with_ability(indestructible_at_half_life())
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other().token(false)),
                vec![],
                may(Effect::seq(vec![
                    Effect::exile(Objects::Triggering).named("exiled"),
                    // "If you do": it was exiled.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        // "That card": as it is in exile, not as the
                        // creature last existed.
                        token_copy(
                            Objects::named("exiled"),
                            CopyExceptions {
                                set_types: Some(vec![CardType::Enchantment]),
                                ..Default::default()
                            },
                        ),
                    ),
                ])),
            )
            .with_text("Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that card, except it's an enchantment and loses all other card types."),
        )
}
