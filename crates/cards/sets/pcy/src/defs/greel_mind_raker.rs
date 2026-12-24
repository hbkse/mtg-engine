use crate::helpers::*;
use crate::ids::GREEL_MIND_RAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Greel, Mind Raker: {X}{B}, {T}, Discard two cards: Target player discards X cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREEL_MIND_RAKER,
        "Greel, Mind Raker",
        "{3}{B}{B}",
        &["Horror", "Spellshaper"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}{B}"),
                Cost::Tap,
                Cost::discard_cards(ObjectFilter::card_in_hand(), 2, vec![]),
            ],
            vec![TargetSpec::player()],
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
        )
        .with_text("{X}{B}, {T}, Discard two cards: Target player discards X cards at random."),
    )
}
