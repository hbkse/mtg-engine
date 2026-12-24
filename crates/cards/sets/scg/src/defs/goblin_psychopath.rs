use crate::ids::GOBLIN_PSYCHOPATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Psychopath: Whenever this creature attacks or blocks, flip a coin. If you lose the flip, the next time it would deal combat damage this turn, it deals that damage to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_PSYCHOPATH,
        "Goblin Psychopath",
        "{3}{R}",
        &["Goblin", "Mutant"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::flip_coin(
                None,
                Some(
                    DamageShield::dealt_by(Objects::This)
                        .combat()
                        .next_time()
                        .redirect_to(DamageTo::Players(PlayerRef::Controller))
                        .effect(),
                ),
            ),
        )
        .with_text("Whenever this creature attacks or blocks, flip a coin. If you lose the flip, the next time it would deal combat damage this turn, it deals that damage to you instead."),
    )
}
