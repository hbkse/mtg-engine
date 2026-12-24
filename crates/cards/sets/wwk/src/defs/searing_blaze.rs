use crate::ids::SEARING_BLAZE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Searing Blaze: Searing Blaze deals 1 damage to target player or planeswalker and 1 damage to target creature that player or that planeswalker's controller controls.
// Landfall — If you had a land enter the battlefield under your control this turn, Searing Blaze deals 3 damage to that player or planeswalker and 3 damage to that creature instead.
pub fn card() -> CardDefinition {
    let damage = |n: i32| {
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(n),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Fixed(n),
            },
        ])
    };
    CardDefinition::instant(SEARING_BLAZE, "Searing Blaze", "{R}{R}").spell(
        vec![
            TargetSpec::player_or_planeswalker(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target_or_its_controller(0))
                .separate_word(),
        ],
        Effect::if_else(
            Condition::Happened {
                event: EventFilter::new(EventKind::Entered).object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                window: Window::ThisTurn,
            },
            damage(3),
            damage(1),
        ),
    )
}
