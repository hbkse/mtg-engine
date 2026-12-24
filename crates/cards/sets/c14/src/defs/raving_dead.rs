use crate::ids::RAVING_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Raving Dead: Deathtouch
// At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able.
// Whenever this creature deals combat damage to a player, that player loses half their life, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVING_DEAD, "Raving Dead", "{4}{B}", &["Zombie"], 2, 6)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Two players: the opponent chosen at random is the only one.
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::AttacksPlayerIfAble(Who::Opponent),
            ))),
        )
        .with_text("At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                    round_up: false,
                },
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player loses half their life, rounded down."),
    )
}
