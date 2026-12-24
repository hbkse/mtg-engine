use crate::helpers::*;
use crate::ids::STREAM_OF_UNCONSCIOUSNESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stream of Unconsciousness: Target creature gets -4/-0 until end of turn. If you control a Wizard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        STREAM_OF_UNCONSCIOUSNESS,
        "Stream of Unconsciousness",
        "{U}",
    )
    .also_type(CardType::Kindred)
    .with_subtypes(&["Wizard"])
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -4, 0),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Wizard")),
                Effect::draw(1),
            ),
        ]),
    )
}
