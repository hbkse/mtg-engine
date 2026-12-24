use crate::helpers::*;
use crate::ids::SNOOPING_PAGE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Snooping Page: Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature can't be blocked this turn.
// Whenever this creature deals combat damage to a player, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNOOPING_PAGE,
        "Snooping Page",
        "{1}{W}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            repartee(),
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you draw a card and lose 1 life."),
    )
}
