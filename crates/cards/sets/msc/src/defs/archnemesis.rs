use crate::helpers::*;
use crate::ids::ARCHNEMESIS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ControllerFilter;

// Archnemesis: Enchant opponent
// Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain 2 life.
// Whenever a player attacks you, you may attach this Aura to that player.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        ARCHNEMESIS,
        "Archnemesis",
        "{1}{U}{B}",
        ControllerFilter::Opponent,
    )
    .with_ability(
        // Rule 508.3e: once, however many creatures attack that player.
        Ability::triggered(
            Trigger::On(
                EventFilter::attacked(Who::You)
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::EnchantedPlayer),
                Effect::draw(1),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain 2 life."),
    )
    .with_ability(
        // Rule 303.4j: that player is the one opponent it can enchant.
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::Opponent,
                defender: Who::You,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::attach_to_an_opponent(Objects::This)),
            },
        )
        .with_text("Whenever a player attacks you, you may attach this Aura to that player."),
    )
}
