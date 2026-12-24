use crate::helpers::*;
use crate::ids::SPRITE_NOBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sprite Noble: Flying
// Other creatures you control with flying get +0/+1.
// {T}: Other creatures you control with flying get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let other_fliers = || {
        creatures_you_control()
            .other()
            .with_keyword(Keyword::Flying)
    };
    CardDefinition::creature(
        SPRITE_NOBLE,
        "Sprite Noble",
        "{1}{U}{U}",
        &["Faerie", "Noble"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(other_fliers(), 0, 1))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Fixed as it resolves (611.2c).
            Effect::Pump {
                what: Objects::Matching(other_fliers()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{T}: Other creatures you control with flying get +1/+0 until end of turn."),
    )
}
