use crate::ids::EXTRACT_THE_TRUTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extract the Truth: Choose one —
// • Target opponent reveals their hand. You may choose a creature, enchantment, or planeswalker card from it. That player discards that card.
// • Target opponent sacrifices an enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTRACT_THE_TRUTH, "Extract the Truth", "{1}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().controlled_by_target(0),
                )),
                // "You may choose": up to one.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().any_type(&[
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent().any_type(&[CardType::Enchantment]),
                count: Amount::Fixed(1),
            },
        ),
    ])
}
