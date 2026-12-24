use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::SUFFOCATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Suffocation: Cast this spell only if you were dealt damage this turn by a red instant or sorcery spell.
// Suffocation deals 4 damage to the controller of the last red instant or sorcery spell that dealt damage to you this turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    let damage = || {
        EventFilter::new(EventKind::DamageDealt)
            .with(EventPredicate::PlayerIs(PlayerRef::Controller))
            .source(
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .color(Color::Red),
            )
    };
    CardDefinition::instant(SUFFOCATION, "Suffocation", "{1}{U}")
        .with_ability(Ability::CastOnly(Condition::Happened {
            event: damage(),
            window: Window::ThisTurn,
        }))
        .spell(
            // Rule 608.2h: the spell's controller, though it's gone.
            vec![],
            then_draw_next_upkeep(Effect::seq(vec![
                Effect::call(
                    "spell",
                    Objects::InEvents {
                        event: Box::new(damage().latest()),
                        window: Window::ThisTurn,
                        role: EventRole::Source,
                    },
                ),
                Effect::damage(
                    4,
                    DamageTo::Players(PlayerRef::ControllerOf(That::Called("spell".into()))),
                ),
            ])),
        )
}
