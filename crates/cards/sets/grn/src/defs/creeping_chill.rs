use crate::ids::CREEPING_CHILL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Creeping Chill: Creeping Chill deals 3 damage to each opponent and you gain 3 life.
// When Creeping Chill is put into your graveyard from your library, you may exile it. If you do, Creeping Chill deals 3 damage to each opponent and you gain 3 life.
pub fn card() -> CardDefinition {
    let drain = || {
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(3),
            },
            Effect::gain_life(3),
        ])
    };
    CardDefinition::sorcery(CREEPING_CHILL, "Creeping Chill", "{3}{B}")
        .with_ability(
            // Rule 113.6k: it works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Library,
                ),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::This),
                        // "If you do": it was exiled by this resolution.
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::CountEvents {
                                    event: EventFilter::new(EventKind::ZoneChange)
                                        .to(FilterZone::Exile),
                                    window: Window::ThisResolution,
                                },
                                n: 1,
                            },
                            drain(),
                        ),
                    ])),
                },
            )
            .with_text("When Creeping Chill is put into your graveyard from your library, you may exile it. If you do, Creeping Chill deals 3 damage to each opponent and you gain 3 life."),
        )
        .spell(vec![], drain())
}
