use crate::helpers::*;
use crate::ids::THE_BALROG_OF_MORIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Balrog of Moria: Trample, haste
// When The Balrog of Moria dies, you may exile it. When you do, for each opponent, exile up to one target creature that player controls.
// Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)
// When you cycle this card, create two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_BALROG_OF_MORIA, "The Balrog of Moria", "{4}{B}{B}{R}", &["Avatar", "Demon"], 8, 8)
        .legendary()
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Triggering).named("exiled"),
                        // Rule 603.12: a reflexive trigger, only if it was
                        // exiled. Each target is controlled by a different
                        // opponent.
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::ReflexiveTrigger {
                                targets: vec![
                                    TargetSpec::object(opponents_creature()).optional(),
                                ],
                                effect: Box::new(Effect::exile(Objects::EachTarget)),
                            },
                        ),
                    ])),
                },
            )
            .with_text("When The Balrog of Moria dies, you may exile it. When you do, for each opponent, exile up to one target creature that player controls."),
        )
        .with_ability(Ability::cycling("{3}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::create_tokens(token("ltc", token_ids::TREASURE), 2),
            )
            .with_text("When you cycle this card, create two Treasure tokens."),
        )
}
