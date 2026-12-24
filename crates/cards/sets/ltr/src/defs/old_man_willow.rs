use crate::helpers::*;
use crate::ids::OLD_MAN_WILLOW;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Old Man Willow: Old Man Willow's power and toughness are each equal to the number of lands you control.
// Whenever Old Man Willow attacks, you may sacrifice another creature or a token. When you do, target creature an opponent controls gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        OLD_MAN_WILLOW,
        "Old Man Willow",
        "{2}{B}{G}",
        &["Treefolk"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::permanent().token(true),
                    ]),
                },
                // Rule 603.12: a reflexive triggered ability.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature())],
                    effect: Box::new(Effect::pump(0, -2, -2)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Old Man Willow attacks, you may sacrifice another creature or a token. When you do, target creature an opponent controls gets -2/-2 until end of turn."),
    )
}
