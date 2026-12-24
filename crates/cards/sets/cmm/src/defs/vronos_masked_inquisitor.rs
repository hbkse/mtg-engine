use crate::helpers::*;
use crate::ids::VRONOS_MASKED_INQUISITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Vronos, Masked Inquisitor: +1: Up to two other target planeswalkers you control phase out at the beginning of the next end step. (Treat them and anything attached to them as though they don't exist until your next turn.)
// −2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand.
// −7: Target artifact you control becomes a 9/9 Construct artifact creature and gains vigilance, indestructible, and "This creature can't be blocked."
pub fn card() -> CardDefinition {
    let mut construct = becomes_construct(
        "Construct",
        9,
        9,
        &[Keyword::Vigilance, Keyword::Indestructible],
    );
    construct
        .add_abilities
        .push(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }));
    CardDefinition::planeswalker(VRONOS_MASKED_INQUISITOR, "Vronos, Masked Inquisitor", "{3}{U}{U}", "Vronos", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::object(planeswalkers_you_control().other()).up_to(Amount::Fixed(2))],
                // Rule 603.7c: those planeswalkers, whatever they are by
                // then.
                Effect::seq(vec![
                    Effect::call("them", Objects::EachTarget),
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::phase_out(Objects::named("them")),
                    ),
                ]),
            )
            .with_text("+1: Up to two other target planeswalkers you control phase out at the beginning of the next end step."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(nonland_permanent().opponent_controls())
                    .one_per_controller()],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("−2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![TargetSpec::object(artifact()).you_control()],
                // Rule 205.1b: it keeps its other types. Rule 611.2a: no
                // duration, so it lasts.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(construct),
                    until_end_of_turn: false,
                },
            )
            .with_text("−7: Target artifact you control becomes a 9/9 Construct artifact creature and gains vigilance, indestructible, and \"This creature can't be blocked.\""),
        )
}
