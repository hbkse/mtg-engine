use crate::ids::GUTTURAL_RESPONSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Guttural Response: Counter target blue instant spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUTTURAL_RESPONSE, "Guttural Response", "{R/G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .with_type(CardType::Instant)
                .color(Color::Blue),
        )],
        Effect::counter(0),
    )
}
