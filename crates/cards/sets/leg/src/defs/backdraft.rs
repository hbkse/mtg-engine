use crate::ids::BACKDRAFT;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Backdraft: Choose a player who cast one or more sorcery spells this turn. Backdraft deals damage to that player equal to half the damage dealt by one of those sorcery spells this turn, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BACKDRAFT, "Backdraft", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseOneOf(Objects::InEvents {
                event: Box::new(EventFilter::cast(
                    Who::Any,
                    ObjectFilter::spell().with_type(CardType::Sorcery),
                )),
                window: Window::ThisTurn,
                role: EventRole::Object,
            })
            .named("spell"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Called("spell".into()))),
                amount: Amount::Half {
                    of: Box::new(Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt).source(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("spell")),
                        ),
                        window: Window::ThisTurn,
                    }),
                    round_up: false,
                },
            },
        ]),
    )
}
