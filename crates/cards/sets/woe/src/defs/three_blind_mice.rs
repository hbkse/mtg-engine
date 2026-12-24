use crate::helpers::*;
use crate::ids::THREE_BLIND_MICE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Three Blind Mice: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Create a 1/1 white Mouse creature token.
// II, III — Create a token that's a copy of target token you control.
// IV — Creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THREE_BLIND_MICE, "Three Blind Mice", "{2}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("woe", token_ids::MOUSE), 1),
            )
            .with_text("I — Create a 1/1 white Mouse creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().token(true).you_control(),
                )],
                token_copy(Objects::Target(0), CopyExceptions::default()),
            )
            .with_text("II, III — Create a token that's a copy of target token you control."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
                ]),
            )
            .with_text(
                "IV — Creatures you control get +1/+1 and gain vigilance until end of turn.",
            ),
        )
}
