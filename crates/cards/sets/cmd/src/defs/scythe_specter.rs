use crate::helpers::*;
use crate::ids::SCYTHE_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Scythe Specter: Flying
// Whenever this creature deals combat damage to a player, each opponent discards a card. Each player who discarded a card with the greatest mana value among cards discarded this way loses life equal to that mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCYTHE_SPECTER, "Scythe Specter", "{4}{B}{B}", &["Specter"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    discard_for(1, PlayerRef::EachOpponent).named("discarded"),
                    // Two players: the one opponent's card is the only one
                    // discarded, so it has the greatest mana value.
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Aggregate {
                            over: Objects::named("discarded"),
                            what: Aggregate::GreatestManaValue,
                        },
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, each opponent discards a card. Each player who discarded a card with the greatest mana value among cards discarded this way loses life equal to that mana value."),
        )
}
