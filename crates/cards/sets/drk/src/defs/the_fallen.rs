use crate::ids::THE_FALLEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// The Fallen: At the beginning of your upkeep, this creature deals 1 damage to each opponent and planeswalker it has dealt damage to this game.
pub fn card() -> CardDefinition {
    let hurt = || {
        EventFilter::new(EventKind::DamageDealt)
            .source(ObjectFilter::in_zone(FilterZone::Any).among(Objects::This))
    };
    let hurt_you = || Condition::Happened {
        event: hurt().by(Who::Opponent),
        window: Window::ThisGame,
    };
    let walkers = || {
        DamageTo::Each(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .events_during(hurt(), EventRole::Object, Window::ThisGame),
        )
    };
    let hit = |to: DamageTo| Effect::DealDamage {
        from: Objects::This,
        to,
        amount: Amount::Fixed(1),
    };
    CardDefinition::creature(THE_FALLEN, "The Fallen", "{1}{B}{B}{B}", &["Zombie"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::if_else(
                    hurt_you(),
                    hit(DamageTo::Several(vec![
                        DamageTo::Players(PlayerRef::EachOpponent),
                        walkers(),
                    ])),
                    hit(walkers()),
                ),
            )
            .with_text("At the beginning of your upkeep, this creature deals 1 damage to each opponent and planeswalker it has dealt damage to this game."),
        )
}
