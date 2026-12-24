use crate::ids::DEVOUT_DECREE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devout Decree: Exile target creature or planeswalker that's black or red. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVOUT_DECREE, "Devout Decree", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .with_type(Planeswalker)
                .color(Color::Black)
                .color(Color::Red),
        )],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::scry(1)]),
    )
}
