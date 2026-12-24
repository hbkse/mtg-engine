use crate::helpers::*;
use crate::ids::GUILD_ARTISAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guild Artisan: Commander creatures you own have "Whenever this creature attacks a player, if no opponent has more life than that player, you create two Treasure tokens." (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    background(GUILD_ARTISAN, "Guild Artisan", "{1}{R}").with_ability(commander_creatures_have(
        Ability::triggered_if(
            Trigger::attacks(ObjectFilter::attached_self().attacking_player(ControllerFilter::Any)),
            // Your opponents, not you, are compared with the player it
            // attacks (ruling).
            Condition::Not(Box::new(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                    ),
                    n: 1,
                }),
            })),
            vec![],
            Effect::create_tokens(token("clb", token_ids::TREASURE), 2),
        )
        .with_text("Whenever this creature attacks a player, if no opponent has more life than that player, you create two Treasure tokens."),
    ))
}
