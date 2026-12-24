use crate::helpers::*;
use crate::ids::ANT_MAN_REFORMED_ROGUE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ant-Man, Reformed Rogue: Whenever you cast a green spell, Ant-Man gets +1/+0 and gains trample until end of turn.
// Whenever you cast a blue spell, Ant-Man gets -1/-0 until end of turn and can't be blocked this turn.
// Whenever Ant-Man deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANT_MAN_REFORMED_ROGUE,
        "Ant-Man, Reformed Rogue",
        "{2}{G/U}",
        &["Human", "Rogue", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Green)),
            vec![],
            pump_and_grant(Objects::This, 1, 0, Keyword::Trample),
        )
        .with_text("Whenever you cast a green spell, Ant-Man gets +1/+0 and gains trample until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-1, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you cast a blue spell, Ant-Man gets -1/-0 until end of turn and can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Ant-Man deals combat damage to a player, draw a card."),
    )
}
