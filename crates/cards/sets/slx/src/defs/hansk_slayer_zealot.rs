use crate::ids::HANSK_SLAYER_ZEALOT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hansk, Slayer Zealot: At the beginning of your upkeep, target opponent creates three Walker tokens. (They're 2/2 black Zombie creatures.)
// {T}: Hansk, Slayer Zealot deals 2 damage to target creature.
// Whenever a Zombie an opponent controls dies, draw a card.
//
// The token data has no Walker token, so it's defined here.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANSK_SLAYER_ZEALOT,
        "Hansk, Slayer Zealot",
        "{2}{R}{G}",
        &["Human", "Archer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                CardDefinition::creature_token("Walker", &[Color::Black], &["Zombie"], 2, 2),
                Amount::Fixed(3),
            ),
        )
        .with_text("At the beginning of your upkeep, target opponent creates three Walker tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, DamageTo::Target(0)),
        )
        .with_text("{T}: Hansk, Slayer Zealot deals 2 damage to target creature."),
    )
    .with_ability(
        // "A Zombie": a permanent of that type, creature or not (109.2).
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Zombie")
                    .opponent_controls(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Zombie an opponent controls dies, draw a card."),
    )
}
