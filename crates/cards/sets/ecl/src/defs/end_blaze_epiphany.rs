use crate::ids::END_BLAZE_EPIPHANY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// End-Blaze Epiphany: End-Blaze Epiphany deals X damage to target creature. When that creature dies this turn, exile a number of cards from the top of your library equal to its power, then choose a card exiled this way. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(END_BLAZE_EPIPHANY, "End-Blaze Epiphany", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            // Rule 603.7b: a delayed trigger that lasts this turn; "its
            // power" is the creature's as it last existed on the
            // battlefield (608.2h).
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        }),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: Some(1),
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .this_turn(),
        ]),
    )
}
