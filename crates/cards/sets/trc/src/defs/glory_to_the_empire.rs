use crate::helpers::*;
use crate::ids::GLORY_TO_THE_EMPIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Glory to the Empire!: When this enchantment enters, create a number of 2/1 red Klingon Warrior creature tokens with haste equal to the number of opponents you have.
// Creatures you control have melee. (Whenever a creature with melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLORY_TO_THE_EMPIRE, "Glory to the Empire!", "{5}{R}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::KLINGON_WARRIOR),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::All(vec![])),
                },
            ))
            .with_text("When this enchantment enters, create a number of 2/1 red Klingon Warrior creature tokens with haste equal to the number of opponents you have."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::melee()),
        }))
}
