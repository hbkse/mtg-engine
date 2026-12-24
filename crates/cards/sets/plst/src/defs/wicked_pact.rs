use crate::helpers::*;
use crate::ids::WICKED_PACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wicked Pact: Destroy two target nonblack creatures. You lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WICKED_PACT, "Wicked Pact", "{1}{B}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().not_color(Color::Black))
                .exactly(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            lose(5, PlayerRef::Controller),
        ]),
    )
}
