use crate::ids::ELLIE_BRICK_MASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Ellie, Brick Master: Distract the Horde — Whenever a player attacks one of your opponents, that attacking player creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's attacking that opponent.
// Partner—Survivors (You can have two commanders if both have this ability.)
//
// The token data has no Cordyceps Infected token, so it's defined here.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELLIE_BRICK_MASTER, "Ellie, Brick Master", "{1}{R}", &["Human", "Survivor"], 2, 1)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            // Rule 508.3e: once for each player attacked.
            Ability::triggered(
                Trigger::AttacksPlayer { attacker: Who::Any, defender: Who::Opponent },
                vec![],
                Effect::seq(vec![
                    // Rule 508.1: only the active player attacks.
                    Effect::CreateTokens {
                        player: PlayerRef::ActivePlayer,
                        token: Box::new(CardDefinition::creature_token(
                            "Cordyceps Infected",
                            &[Color::Black],
                            &["Fungus", "Zombie"],
                            1,
                            1,
                        )),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }
                    .named("created"),
                    // Rule 508.4: attacking the player the effect names.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::Triggering,
                    },
                ]),
            )
            .with_text("Distract the Horde — Whenever a player attacks one of your opponents, that attacking player creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's attacking that opponent."),
        )
}
