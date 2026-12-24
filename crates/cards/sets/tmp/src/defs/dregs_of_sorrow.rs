use crate::ids::DREGS_OF_SORROW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dregs of Sorrow: Destroy X target nonblack creatures. Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREGS_OF_SORROW, "Dregs of Sorrow", "{X}{4}{B}").spell(
        // Rule 601.2c: exactly X targets.
        vec![
            TargetSpec::object(ObjectFilter::creature().not_color(Color::Black)).exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        ]),
    )
}
