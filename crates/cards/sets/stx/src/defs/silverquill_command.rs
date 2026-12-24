use crate::helpers::*;
use crate::ids::SILVERQUILL_COMMAND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silverquill Command: Choose two —
// • Target creature gets +3/+3 and gains flying until end of turn.
// • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
// • Target player draws a card and loses 1 life.
// • Target opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SILVERQUILL_COMMAND, "Silverquill Command", "{2}{W}{B}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 3, 3),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ]),
            ),
            (
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(2),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(1),
                    },
                ]),
            ),
            (
                vec![TargetSpec::opponent()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
        ],
    )
}
