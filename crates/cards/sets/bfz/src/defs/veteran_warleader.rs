use crate::helpers::*;
use crate::ids::VETERAN_WARLEADER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Veteran Warleader's power and toughness are each equal to the number of creatures you control.
// Tap another untapped Ally you control: This creature gains your choice of first strike, vigilance, or trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_WARLEADER,
        "Veteran Warleader",
        "{1}{G}{W}",
        &["Human", "Soldier", "Ally"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::creature()
                    .subtype("Ally")
                    .you_control()
                    .tapped(false)
                    .other(), 1)],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Tap another untapped Ally you control: This creature gains your choice of first strike, vigilance, or trample until end of turn."),
    )
}
