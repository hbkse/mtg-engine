use crate::ids::ANGRATHS_RAMPAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angrath's Rampage: Choose one —
// • Target player sacrifices an artifact of their choice.
// • Target player sacrifices a creature of their choice.
// • Target player sacrifices a planeswalker of their choice.
pub fn card() -> CardDefinition {
    let sacrifice = |t: CardType| {
        (
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent().with_type(t),
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::sorcery(ANGRATHS_RAMPAGE, "Angrath's Rampage", "{B}{R}").modal(vec![
        sacrifice(CardType::Artifact),
        sacrifice(CardType::Creature),
        sacrifice(CardType::Planeswalker),
    ])
}
