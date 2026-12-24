use crate::helpers::*;
use crate::ids::NICOL_BOLAS_PLANESWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nicol Bolas, Planeswalker: +3: Destroy target noncreature permanent.
// −2: Gain control of target creature.
// −9: Nicol Bolas deals 7 damage to target player or planeswalker. That player or that planeswalker's controller discards seven cards, then sacrifices seven permanents of their choice.
pub fn card() -> CardDefinition {
    // "Discards seven cards, then sacrifices seven permanents" for the
    // target player, or the target planeswalker's controller (only one of
    // the two denotes a player).
    let ruin = |who: PlayerRef| Effect::ForEachPlayer {
        players: who,
        effect: Box::new(Effect::seq(vec![
            discard_for(7, PlayerRef::ThatPlayer),
            Effect::PlayerSacrifices {
                player: PlayerRef::ThatPlayer,
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(7),
            },
        ])),
    };
    CardDefinition::planeswalker(
        NICOL_BOLAS_PLANESWALKER,
        "Nicol Bolas, Planeswalker",
        "{4}{U}{B}{B}{R}",
        "Bolas",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            3,
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("+3: Destroy target noncreature permanent."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("−2: Gain control of target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(7),
                },
                ruin(PlayerRef::Target(0)),
                ruin(PlayerRef::ControllerOfTarget(0)),
            ]),
        )
        .with_text("−9: Nicol Bolas deals 7 damage to target player or planeswalker. That player or that planeswalker's controller discards seven cards, then sacrifices seven permanents of their choice."),
    )
}
