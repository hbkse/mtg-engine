use crate::helpers::*;
use crate::ids::IXIDRON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ixidron: As this creature enters, turn all other nontoken creatures face down. (They're 2/2 creatures.)
// Ixidron's power and toughness are each equal to the number of face-down creatures on the battlefield.
pub fn card() -> CardDefinition {
    let face_down = || count(ObjectFilter::creature().face_down(true));
    CardDefinition::creature(IXIDRON, "Ixidron", "{3}{U}{U}", &["Illusion"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: face_down(),
                toughness: face_down(),
            },
        ))
        // Rules 708.2a, 614.1c.
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::TurnFaceDown(Objects::Matching(
                ObjectFilter::creature().other().token(false),
            ))),
        }))
}
