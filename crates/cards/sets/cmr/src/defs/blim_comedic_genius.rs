use crate::helpers::*;
use crate::ids::BLIM_COMEDIC_GENIUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blim, Comedic Genius: Flying
// Whenever Blim deals combat damage to a player, that player gains control of target permanent you control. Then each player loses life and discards cards equal to the number of permanents they control but don't own.
pub fn card() -> CardDefinition {
    // Each player's own number (rule 608.2c).
    let borrowed = || {
        count(
            ObjectFilter::permanent()
                .controlled_by_that_player()
                .with(!Predicate::Owner(ControllerFilter::ThatPlayer)),
        )
    };
    CardDefinition::creature(BLIM_COMEDIC_GENIUS, "Blim, Comedic Genius", "{2}{B}{R}", &["Imp"], 4, 3)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::seq(vec![
                // Rule 611.2a: no duration, so it lasts.
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Triggering,
                    until_end_of_turn: false,
                },
                Effect::LoseLife {
                    player: PlayerRef::EachPlayer,
                    amount: borrowed(),
                },
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: Some(borrowed()),
                },
            ]),
        )
        .with_text("Whenever Blim deals combat damage to a player, that player gains control of target permanent you control. Then each player loses life and discards cards equal to the number of permanents they control but don't own."),
    )
}
