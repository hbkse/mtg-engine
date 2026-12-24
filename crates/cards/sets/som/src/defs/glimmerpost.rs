use crate::helpers::*;
use crate::ids::GLIMMERPOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Glimmerpost: When this land enters, you gain 1 life for each Locus on the battlefield.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(GLIMMERPOST, "Glimmerpost")
        .with_subtypes(&["Locus"])
        .with_ability(
            Ability::when_enters(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::permanent().subtype("Locus")),
            })
            .with_text("When this land enters, you gain 1 life for each Locus on the battlefield."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
