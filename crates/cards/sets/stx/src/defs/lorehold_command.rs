use crate::helpers::*;
use crate::ids::LOREHOLD_COMMAND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lorehold Command: Choose two —
// • Create a 3/2 red and white Spirit creature token.
// • Creatures you control get +1/+0 and gain indestructible and haste until end of turn.
// • Lorehold Command deals 3 damage to any target. Target player gains 3 life.
// • Sacrifice a permanent, then draw two cards.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(LOREHOLD_COMMAND, "Lorehold Command", "{3}{R}{W}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: team(),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(team(), Keyword::Indestructible),
                    Effect::gain_keyword(team(), Keyword::Haste),
                ]),
            ),
            (
                vec![
                    TargetSpec::any_target(),
                    TargetSpec::player().separate_word(),
                ],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    Effect::GainLife {
                        player: PlayerRef::Target(1),
                        amount: Amount::Fixed(3),
                    },
                ]),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::permanent(),
                        count: Amount::Fixed(1),
                    },
                    Effect::draw(2),
                ]),
            ),
        ],
    )
}
