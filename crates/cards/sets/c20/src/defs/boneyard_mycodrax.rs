use crate::helpers::*;
use crate::ids::BONEYARD_MYCODRAX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Boneyard Mycodrax's power and toughness are each equal to the number of other creature cards in your graveyard.
// Scavenge {4}{B} ({4}{B}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)
pub fn card() -> CardDefinition {
    let other_creature_cards = || count(creature_card_in_your_graveyard().other());
    CardDefinition::creature(
        BONEYARD_MYCODRAX,
        "Boneyard Mycodrax",
        "{2}{B}",
        &["Fungus"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability, in every zone.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: other_creature_cards(),
            toughness: other_creature_cards(),
        },
    ))
    .with_ability(Ability::scavenge("{4}{B}"))
}
