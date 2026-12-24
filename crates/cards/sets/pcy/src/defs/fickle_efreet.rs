use crate::ids::FICKLE_EFREET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Fickle Efreet: Whenever this creature attacks or blocks, flip a coin at end of combat. If you lose the flip, an opponent gains control of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FICKLE_EFREET, "Fickle Efreet", "{3}{R}", &["Efreet"], 5, 2).with_ability(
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
            // Rules 511.2 / 705.2; rule 400.7: this object only.
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::FlipCoin {
                    player: PlayerRef::Controller,
                    won: None,
                    lost: Some(Box::new(Effect::GainControl {
                        what: Objects::Matching(ObjectFilter::attached_self()),
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    })),
                },
            ),
        )
        .with_text("Whenever this creature attacks or blocks, flip a coin at end of combat. If you lose the flip, an opponent gains control of this creature."),
    )
}
