use crate::helpers::*;
use crate::ids::EFREET_WEAPONMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Efreet Weaponmaster: First strike
// When this creature enters or is turned face up, another target creature you control gets +3/+0 until end of turn.
// Morph {2}{U}{R}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EFREET_WEAPONMASTER,
        "Efreet Weaponmaster",
        "{3}{U}{R}{W}",
        &["Efreet", "Monk"],
        4,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("When this creature enters or is turned face up, another target creature you control gets +3/+0 until end of turn."),
    )
    .with_ability(Ability::morph("{2}{U}{R}{W}"))
}
