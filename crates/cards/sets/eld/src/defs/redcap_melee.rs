use crate::ids::REDCAP_MELEE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Redcap Melee: Redcap Melee deals 4 damage to target creature or planeswalker. If a nonred permanent is dealt damage this way, you sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDCAP_MELEE, "Redcap Melee", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Planeswalker),
        )],
        Effect::seq(vec![
            Effect::damage(4, 0),
            // Rule 120.3: only if damage was actually dealt to a nonred
            // permanent by this spell (prevented damage isn't).
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with(Predicate::IsTarget(0))
                                .not_color(Color::Red),
                        ),
                    window: Window::ThisTurn,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            ),
        ]),
    )
}
