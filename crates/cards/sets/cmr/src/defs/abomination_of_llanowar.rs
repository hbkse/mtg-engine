use crate::helpers::*;
use crate::ids::ABOMINATION_OF_LLANOWAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Abomination of Llanowar: Vigilance; menace (This creature can't be blocked except by two or more creatures.)
// Abomination of Llanowar's power and toughness are each equal to the number of Elves you control plus the number of Elf cards in your graveyard.
pub fn card() -> CardDefinition {
    // Nothing is in both zones, so one count adds them.
    let elves = || {
        count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().subtype("Elf").you_control(),
            ObjectFilter::card_in_graveyard().subtype("Elf").you_own(),
        ]))
    };
    CardDefinition::creature(
        ABOMINATION_OF_LLANOWAR,
        "Abomination of Llanowar",
        "{1}{B}{G}",
        &["Elf", "Horror"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: elves(),
            toughness: elves(),
        },
    ))
}
