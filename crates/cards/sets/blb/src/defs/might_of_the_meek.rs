use crate::helpers::*;
use crate::ids::MIGHT_OF_THE_MEEK;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Might of the Meek: Target creature gains trample until end of turn. It also gets +1/+0 until end of turn if you control a Mouse.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_OF_THE_MEEK, "Might of the Meek", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Mouse").you_control()),
                Effect::pump(0, 1, 0),
            ),
            Effect::draw(1),
        ]),
    )
}
