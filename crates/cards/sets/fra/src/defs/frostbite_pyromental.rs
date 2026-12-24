use crate::ids::FROSTBITE_PYROMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Frostbite Pyromental: Trample, haste Whenever this creature deals combat damage to a player, draw two cards. At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTBITE_PYROMENTAL,
        "Frostbite Pyromental",
        "{U}{R}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(2),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw two cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
