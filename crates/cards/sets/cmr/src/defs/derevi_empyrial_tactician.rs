use crate::helpers::*;
use crate::ids::DEREVI_EMPYRIAL_TACTICIAN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Derevi, Empyrial Tactician: Flying
// When Derevi enters and whenever a creature you control deals combat damage to a player, you may tap or untap target permanent.
// {1}{G}{W}{U}: Put Derevi onto the battlefield from the command zone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEREVI_EMPYRIAL_TACTICIAN,
        "Derevi, Empyrial Tactician",
        "{G}{W}{U}",
        &["Bird", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
            ]),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("When Derevi enters and whenever a creature you control deals combat damage to a player, you may tap or untap target permanent."),
    )
    .with_ability(
        Ability::Activated(
            ActivatedAbility::new(
                vec![mana("{1}{G}{W}{U}")],
                vec![],
                Effect::put_onto_battlefield(Objects::This),
            )
            .in_command_zone(),
        )
        .with_text("{1}{G}{W}{U}: Put Derevi onto the battlefield from the command zone."),
    )
}
