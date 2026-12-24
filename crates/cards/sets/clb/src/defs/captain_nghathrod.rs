use crate::helpers::*;
use crate::ids::CAPTAIN_NGHATHROD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, EventRole, FilterZone, ObjectFilter, TargetSpec};

// Captain N'ghathrod: Horrors you control have menace.
// Whenever a Horror you control deals combat damage to a player, that player mills that many cards.
// At the beginning of your end step, choose target artifact or creature card in an opponent's graveyard that was put there from their library this turn. Put it onto the battlefield under your control.
pub fn card() -> CardDefinition {
    let horrors = || ObjectFilter::permanent().subtype("Horror").you_control();
    CardDefinition::creature(CAPTAIN_NGHATHROD, "Captain N'ghathrod", "{3}{U}{B}", &["Horror", "Pirate"], 3, 6)
        .legendary()
        .with_ability(Ability::grant(horrors(), Keyword::Menace))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(horrors(), Some(true), DamageRecipient::Player(Who::Any)),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever a Horror you control deals combat damage to a player, that player mills that many cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .owned_by(ControllerFilter::Opponent)
                        .events_this_turn(
                            EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Library)
                                .to(FilterZone::Graveyard),
                            EventRole::Object,
                        ),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, choose target artifact or creature card in an opponent's graveyard that was put there from their library this turn. Put it onto the battlefield under your control."),
        )
}
