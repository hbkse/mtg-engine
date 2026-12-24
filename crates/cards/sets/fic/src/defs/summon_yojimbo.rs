use crate::helpers::*;
use crate::ids::SUMMON_YOJIMBO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Yojimbo: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Exile target artifact, enchantment, or tapped creature an opponent controls.
// II, III — Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures.
// IV — Create X Treasure tokens, where X is the number of opponents who control a creature with power 4 or greater.
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_YOJIMBO, "Summon: Yojimbo", "{3}{W}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Samurai"])
        .with_pt(5, 5)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().opponent_controls().any_of(vec![
                        artifact_or_enchantment(),
                        ObjectFilter::creature().tapped(true),
                    ]),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("I — Exile target artifact, enchantment, or tapped creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                // Rules 113.1b / 611.2a: the controller has the cost to attack
                // them until their next turn; planeswalkers aren't covered.
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{2}")),
                ))),
            )
            .with_text("II, III — Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("fic", token_ids::TREASURE),
                    Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(one_exists(
                            ObjectFilter::creature()
                                .min_power(4)
                                .controlled_by_that_player(),
                        )),
                    },
                ),
            )
            .with_text("IV — Create X Treasure tokens, where X is the number of opponents who control a creature with power 4 or greater."),
        )
        .with_keywords(&[Keyword::Vigilance])
}
