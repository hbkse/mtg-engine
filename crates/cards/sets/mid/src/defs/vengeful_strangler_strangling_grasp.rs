use crate::helpers::*;
use crate::ids::VENGEFUL_STRANGLER_STRANGLING_GRASP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeful Strangler: This creature can't block.
// When this creature dies, return it to the battlefield transformed under your control attached to target creature or planeswalker an opponent controls.
// // Strangling Grasp: Enchant creature or planeswalker an opponent controls
// At the beginning of your upkeep, enchanted permanent's controller sacrifices a nonland permanent of their choice, then that player loses 1 life.
pub fn card() -> CardDefinition {
    let grasp = CardDefinition::aura(
        VENGEFUL_STRANGLER_STRANGLING_GRASP,
        "Strangling Grasp",
        "",
        creature_or_planeswalker().opponent_controls(),
    )
    .with_color_indicator(&[Color::Black])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::ControllerOfAttached,
                    filter: nonland_permanent(),
                    count: Amount::Fixed(1),
                },
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfAttached,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, enchanted permanent's controller sacrifices a nonland permanent of their choice, then that player loses 1 life."),
    );
    CardDefinition::creature(
        VENGEFUL_STRANGLER_STRANGLING_GRASP,
        "Vengeful Strangler",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    // Rules 712.11a / 303.4f: it enters attached to the target.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                creature_or_planeswalker().opponent_controls(),
            )],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None)
                .attached_to(Objects::Target(0)),
        )
        .with_text("When this creature dies, return it to the battlefield transformed under your control attached to target creature or planeswalker an opponent controls."),
    )
    .with_back_face(grasp)
}
