use crate::ids::SAMITE_MINISTRATION;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Samite Ministration: Prevent all damage that would be dealt to you this turn by a source of your choice. Whenever damage from a black or red source is prevented this way this turn, you gain that much life.
pub fn card() -> CardDefinition {
    // Rule 603.7b: "whenever ... this turn" is a delayed triggered ability,
    // about what this spell's shield prevents.
    CardDefinition::instant(SAMITE_MINISTRATION, "Samite Ministration", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                    EventFilter::new(EventKind::ShieldPrevented)
                        .source(ObjectFilter::in_zone(FilterZone::Any).this())
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .color(Color::Black)
                                .color(Color::Red),
                        ),
                ))),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            ),
        ]),
    )
}
