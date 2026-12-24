use crate::helpers::*;
use crate::ids::DODGY_JALOPY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dodgy Jalopy: Trample
// Dodgy Jalopy's power is equal to the greatest mana value among creatures you control.
// Crew 3
// Scavenge {2}{G} ({2}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DODGY_JALOPY, "Dodgy Jalopy", "{2}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 5)
        .star_pt(true, false)
        .with_keywords(&[Keyword::Trample])
        // Rule 604.3: a characteristic-defining ability, in every zone
        // (ruling).
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestManaValue,
                },
                toughness: Amount::Fixed(5),
            },
        ))
        .with_ability(Ability::crew(3))
        .with_ability(Ability::scavenge("{2}{G}"))
}
