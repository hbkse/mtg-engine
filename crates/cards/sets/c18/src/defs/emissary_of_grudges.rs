use crate::ids::EMISSARY_OF_GRUDGES;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Emissary of Grudges: Flying, haste
// As this creature enters, secretly choose an opponent.
// Reveal the player you chose: Choose new targets for target spell or ability if it's controlled by the chosen player and if it targets you or a permanent you control. Activate only once.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::permanent().you_control();
    CardDefinition::creature(
        EMISSARY_OF_GRUDGES,
        "Emissary of Grudges",
        "{5}{R}",
        &["Efreet"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecretOpponent))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            ..ActivatedAbility::new(
                vec![Cost::RevealChosenPlayer],
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(ObjectFilter::spell()),
                    TargetFilter::stack_ability(ControllerFilter::Any),
                ]))],
                // Rule 608.2c: any spell or ability can be the target; whose
                // it is and what it targets are asked as this resolves.
                Effect::when(
                    Condition::SpellOrAbilityMatches {
                        what: Objects::Target(0),
                        filter: TargetFilter::AnyOf(vec![
                            TargetFilter::Object(
                                ObjectFilter::spell()
                                    .controlled_by(ControllerFilter::ChosenPlayer)
                                    .any_of(vec![
                                        ObjectFilter::spell()
                                            .targeting_player(ControllerFilter::You),
                                        ObjectFilter::spell().targeting(yours()),
                                    ]),
                            ),
                            TargetFilter::stack_ability(ControllerFilter::ChosenPlayer)
                                .that_targets(Some(yours()), Some(ControllerFilter::You)),
                        ]),
                    },
                    Effect::ChangeAnyTargetsOfTarget { target: Objects::Target(0) },
                ),
            )
        })
        .with_text("Reveal the player you chose: Choose new targets for target spell or ability if it's controlled by the chosen player and if it targets you or a permanent you control. Activate only once."),
    )
}
