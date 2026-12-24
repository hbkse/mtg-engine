use crate::helpers::*;
use crate::ids::YENNA_REDTOOTH_REGENT;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yenna, Redtooth Regent: {2}, {T}: Choose target enchantment you control that doesn't have the same name as another permanent you control. Create a token that's a copy of it, except it isn't legendary. If the token is an Aura, untap Yenna, then scry 2. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YENNA_REDTOOTH_REGENT,
        "Yenna, Redtooth Regent",
        "{2}{G}{W}",
        &["Elf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}"), Cost::Tap],
            // Rule 201.2c: compared with the other permanents you control.
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control()
                    .different_name_from(ObjectFilter::permanent().you_control()),
            )],
            Effect::seq(vec![
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    },
                ).named("created"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("created"),
                        filter: ObjectFilter::permanent().subtype("Aura"),
                    },
                    Effect::seq(vec![Effect::Untap(Objects::This), Effect::scry(2)]),
                ),
            ]),
        )
        .with_text("{2}, {T}: Choose target enchantment you control that doesn't have the same name as another permanent you control. Create a token that's a copy of it, except it isn't legendary. If the token is an Aura, untap Yenna, then scry 2. Activate only as a sorcery."),
    )
}
