use crate::helpers::*;
use crate::ids::SERAPHIC_GREATSWORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Seraphic Greatsword: Equipped creature gets +2/+2.
// Whenever equipped creature attacks the player with the most life or tied for most life, create a 4/4 white Angel creature token with flying that's tapped and attacking that player.
// Equip {4}
pub fn card() -> CardDefinition {
    // "Has the most life or is tied for it": no player has more life.
    let most_life = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        ),
        n: 0,
    };
    CardDefinition::equipment(SERAPHIC_GREATSWORD, "Seraphic Greatsword", "{1}{W}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(
            // Rule 508.1b: attacking a player, not a planeswalker.
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::attacks(ObjectFilter::attached())),
                    condition: Condition::All(vec![
                        Condition::Matches {
                            what: Objects::Attached,
                            filter: ObjectFilter::creature().attacking_player(ControllerFilter::Any),
                        },
                        most_life,
                    ]),
                },
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("cmr", token_ids::ANGEL_4_4_WHITE_FLYING), 1)
                        .tokens_tapped()
                        .named("created"),
                    // Rule 508.4: "that player", the one defending player
                    // of two, wherever the Equipment is by now.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::DefendingPlayer,
                    },
                ]),
            )
            .with_text("Whenever equipped creature attacks the player with the most life or tied for most life, create a 4/4 white Angel creature token with flying that's tapped and attacking that player."),
        )
}
