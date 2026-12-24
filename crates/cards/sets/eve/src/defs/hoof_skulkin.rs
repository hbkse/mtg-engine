use crate::helpers::*;
use crate::ids::HOOF_SKULKIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hoof Skulkin: {3}: Target green creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOOF_SKULKIN, "Hoof Skulkin", "{3}", &["Scarecrow"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Green),
                )],
                Effect::pump(0, 1, 1),
            )
            .with_text("{3}: Target green creature gets +1/+1 until end of turn."),
        )
}
