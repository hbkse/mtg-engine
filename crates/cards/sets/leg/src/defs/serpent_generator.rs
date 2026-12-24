use crate::helpers::*;
use crate::ids::SERPENT_GENERATOR;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Serpent Generator: {4}, {T}: Create a 1/1 colorless Snake artifact creature token. It has "Whenever this creature deals damage to a player, that player gets a poison counter." (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    // No Scryfall token has this ability: the token is defined here.
    let snake = CardDefinition::creature_token("Snake", &[], &["Snake"], 1, 1)
        .also_type(Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::poison_counters(PlayerRef::Triggering, 1),
            )
            .with_text("Whenever this creature deals damage to a player, that player gets a poison counter."),
        );
    CardDefinition::artifact(SERPENT_GENERATOR, "Serpent Generator", "{6}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::create_tokens(snake, 1),
        )
        .with_text("{4}, {T}: Create a 1/1 colorless Snake artifact creature token. It has \"Whenever this creature deals damage to a player, that player gets a poison counter.\""),
    )
}
