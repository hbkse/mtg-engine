use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::INALLA_ARCHMAGE_RITUALIST;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Inalla, Archmage Ritualist: Eminence — Whenever another nontoken Wizard you control enters, if Inalla is in the command zone or on the battlefield, you may pay {1}. If you do, create a token that's a copy of that Wizard. The token gains haste. Exile it at the beginning of the next end step.
// Tap five untapped Wizards you control: Target player loses 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INALLA_ARCHMAGE_RITUALIST,
        "Inalla, Archmage Ritualist",
        "{2}{U}{B}{R}",
        &["Human", "Wizard"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::eminence(
            Trigger::enters(of_type("Wizard").you_control().token(false).other()),
            vec![],
            may_pay(
                "{1}",
                Effect::seq(vec![
                    token_copy(Objects::Triggering, CopyExceptions::default()).named("created"),
                    // Rule 611.2a: haste with no duration, not copiable.
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            ),
        )
        .with_text("Eminence — Whenever another nontoken Wizard you control enters, if Inalla is in the command zone or on the battlefield, you may pay {1}. If you do, create a token that's a copy of that Wizard. The token gains haste. Exile it at the beginning of the next end step."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Wizard").you_control(), 5)],
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(7),
            },
        )
        .with_text("Tap five untapped Wizards you control: Target player loses 7 life."),
    )
}
