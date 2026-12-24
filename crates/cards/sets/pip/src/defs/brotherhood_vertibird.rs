use crate::helpers::*;
use crate::ids::BROTHERHOOD_VERTIBIRD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Brotherhood Vertibird: Flying
// Brotherhood Vertibird's power is equal to the number of artifacts you control.
// Crew 2 (Tap any number of creatures you control with total power 2 or greater: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BROTHERHOOD_VERTIBIRD, "Brotherhood Vertibird", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 4)
        .star_pt(true, false)
        .with_keywords(&[Keyword::Flying])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: artifacts_you_control(),
                toughness: Amount::Fixed(4),
            },
        ))
        .with_ability(Ability::crew(2))
}
