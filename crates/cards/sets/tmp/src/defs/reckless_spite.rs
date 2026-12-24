use crate::ids::RECKLESS_SPITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reckless Spite: Destroy two target nonblack creatures. You lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECKLESS_SPITE, "Reckless Spite", "{1}{B}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().not_color(Black)).exactly(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            },
        ]),
    )
}
