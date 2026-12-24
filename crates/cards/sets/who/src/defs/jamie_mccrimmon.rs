use crate::helpers::*;
use crate::ids::JAMIE_MCCRIMMON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Jamie McCrimmon: Trample
// Whenever you cast a historic spell, Jamie McCrimmon gets +X/+X until end of turn, where X is that spell's mana value. (Artifacts, legendaries, and Sagas are historic.)
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(JAMIE_MCCRIMMON, "Jamie McCrimmon", "{2}{G}", &["Human", "Warrior"], 2, 2)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: that_spells_mana_value(),
                toughness: that_spells_mana_value(),
            },
        )
        .with_text("Whenever you cast a historic spell, Jamie McCrimmon gets +X/+X until end of turn, where X is that spell's mana value."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
