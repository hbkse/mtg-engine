use crate::helpers::*;
use crate::ids::DISORDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color::White;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Disorder: Disorder deals 2 damage to each white creature and each player who controls a white creature.
pub fn card() -> CardDefinition {
    let white = || ObjectFilter::creature().color(White);
    // Rule 120.4d: one instruction, one damage event for the creatures and
    // the players together. There is no "each player who controls ..."
    // recipient, so the players are chosen by who controls a white creature
    // (exact in a two-player game: you, and your one opponent); the
    // creatures are all still there when the players are judged (they are
    // judged before any damage is dealt).
    let to = |players: Option<PlayerRef>| {
        let mut parts = vec![DamageTo::Each(white())];
        parts.extend(players.map(DamageTo::Players));
        DamageTo::Several(parts)
    };
    let deal = |players: Option<PlayerRef>| Effect::DealDamage {
        from: Objects::This,
        to: to(players),
        amount: Amount::Fixed(2),
    };
    let you = || one_exists(white().controlled_by(ControllerFilter::You));
    let they = || one_exists(white().controlled_by(ControllerFilter::Opponent));
    CardDefinition::sorcery(DISORDER, "Disorder", "{1}{R}").spell(
        vec![],
        Effect::if_else(
            you(),
            Effect::if_else(
                they(),
                deal(Some(PlayerRef::EachPlayer)),
                deal(Some(PlayerRef::Controller)),
            ),
            Effect::if_else(they(), deal(Some(PlayerRef::EachOpponent)), deal(None)),
        ),
    )
}
