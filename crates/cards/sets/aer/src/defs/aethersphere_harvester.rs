use crate::ids::AETHERSPHERE_HARVESTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aethersphere Harvester: Flying
// When this Vehicle enters, you get {E}{E} (two energy counters).
// Pay {E}: This Vehicle gains lifelink until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHERSPHERE_HARVESTER, "Aethersphere Harvester", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this Vehicle enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(1)],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            )
            .with_text("Pay {E}: This Vehicle gains lifelink until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
