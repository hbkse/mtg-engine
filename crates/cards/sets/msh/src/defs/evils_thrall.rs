use crate::helpers::*;
use crate::ids::EVILS_THRALL;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Evil's Thrall: Gain control of target creature until end of turn. If you control a Villain with greater mana value than that creature, gain control of that creature until the end of your next turn instead. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    let gain = Effect::GainControl {
        what: Objects::Target(0),
        player: PlayerRef::Controller,
        until_end_of_turn: true,
    };
    let greater_villain =
        ObjectFilter::permanent()
            .subtype("Villain")
            .with(Predicate::ManaValueAmount {
                min: Some(Box::new(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    }),
                    1,
                ))),
                max: None,
            });
    CardDefinition::sorcery(EVILS_THRALL, "Evil's Thrall", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 611.2a: the control change lasts as long as it says.
            Effect::if_else(
                control_at_least(greater_villain, 1),
                Effect::UntilEndOfYourNextTurn(Box::new(gain.clone())),
                gain,
            ),
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
        ]),
    )
}
