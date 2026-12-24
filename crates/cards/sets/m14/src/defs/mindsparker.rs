use crate::ids::MINDSPARKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mindsparker: First strike. Whenever an opponent casts a white or blue instant or sorcery spell, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDSPARKER,
        "Mindsparker",
        "{1}{R}{R}",
        &["Elemental"],
        3,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::triggered(
        Trigger::casts(Who::Opponent, ObjectFilter::spell() .any_type(&[Instant, Sorcery]) .color(Color::White) .color(Color::Blue)),
        vec![],
        Effect::damage(2, PlayerRef::Triggering),
    ).with_text("Whenever an opponent casts a white or blue instant or sorcery spell, this creature deals 2 damage to that player."))
}
