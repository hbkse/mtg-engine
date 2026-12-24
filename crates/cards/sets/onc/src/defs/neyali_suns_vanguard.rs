use crate::helpers::*;
use crate::ids::NEYALI_SUNS_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Neyali, Suns' Vanguard: Attacking tokens you control have double strike.
// Whenever one or more tokens you control attack a player, exile the top card of your library. During any turn you attacked with a token, you may play that card.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::permanent().token(true).you_control();
    CardDefinition::creature(NEYALI_SUNS_VANGUARD, "Neyali, Suns' Vanguard", "{2}{R}{W}", &["Human", "Rebel"], 3, 3)
.legendary()
.with_ability(Ability::grant(tokens().attacking(), Keyword::DoubleStrike))
.with_ability(Ability::triggered(
    Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(tokens().attacking_player(ControllerFilter::Any))),
    vec![],
    Effect::seq(vec![
        Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) }).named("exiled"),
        Effect::MayPlay {
            what: Objects::named("exiled"),
            choose: None,
            until: PlayUntil::WhileExiled,
            free: false,
            cast_only: false,
            terms: PlayTerms {
                condition: Some(Condition::happened_this_turn(
                    EventFilter::attacked(Who::You).object(ObjectFilter::permanent().token(true)),
                )),
                ..Default::default()
            },
        },
    ]),
).with_text("Whenever one or more tokens you control attack a player, exile the top card of your library. During any turn you attacked with a token, you may play that card."))
}
