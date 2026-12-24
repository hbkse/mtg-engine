use crate::helpers::*;
use crate::ids::KOZILEKS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kozilek's Command: Choose two —
// • Target player creates X 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// • Target player scries X, then draws a card.
// • Exile target creature with mana value X or less.
// • Exile up to X target cards from graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KOZILEKS_COMMAND, "Kozilek's Command", "{X}{C}{C}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("mh3", token_ids::ELDRAZI_SPAWN),
                        Amount::X,
                    ),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::ForEachPlayer {
                            players: PlayerRef::Target(0),
                            effect: Box::new(Effect::scry(Amount::X)),
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().max_mana_value_amount(Amount::X),
                    )],
                    Effect::exile(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to_x()],
                    Effect::exile(Objects::EachTarget),
                ),
            ],
        )
}
