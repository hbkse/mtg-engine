use crate::helpers::*;
use crate::ids::SUMMON_PRIMAL_ODIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Summon: Primal Odin: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Gungnir — Destroy target creature an opponent controls.
// II — Zantetsuken — This creature gains "Whenever this creature deals combat damage to a player, that player loses the game."
// III — Hall of Sorrow — Draw two cards. Each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_PRIMAL_ODIN, "Summon: Primal Odin", "{4}{B}{B}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Knight"])
        .with_pt(5, 3)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(opponents_creature())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Gungnir — Destroy target creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 611.2a: no duration, so it lasts while it's on the
                // battlefield.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::triggered(
                            Trigger::this_deals_combat_damage_to_player(),
                            vec![],
                            Effect::LoseGame {
                                player: PlayerRef::Triggering,
                            },
                        )
                        .with_text("Whenever this creature deals combat damage to a player, that player loses the game."),
                    )),
                    until_end_of_turn: false,
                },
            )
            .with_text("II — Zantetsuken — This creature gains \"Whenever this creature deals combat damage to a player, that player loses the game.\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    lose(2, PlayerRef::EachPlayer),
                ]),
            )
            .with_text("III — Hall of Sorrow — Draw two cards. Each player loses 2 life."),
        )
}
