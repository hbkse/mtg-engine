use crate::helpers::*;
use crate::ids::PEPPERSMOKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Peppersmoke: Target creature gets -1/-1 until end of turn. If you control a Faerie, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEPPERSMOKE, "Peppersmoke", "{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Faerie"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, -1, -1),
                // Checked as it resolves.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Faerie")),
                    Effect::draw(1),
                ),
            ]),
        )
}
