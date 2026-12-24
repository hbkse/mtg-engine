use crate::helpers::*;
use crate::ids::VELOHEART_BIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Veloheart Bike: When this Vehicle enters, you gain 2 life.
// {T}: Add one mana of any color.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VELOHEART_BIKE, "Veloheart Bike", "{2}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 2)
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this Vehicle enters, you gain 2 life."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(Ability::crew(2))
}
