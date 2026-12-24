use crate::helpers::*;
use crate::ids::TOPH_GREATEST_EARTHBENDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::Predicate;

// Toph, Greatest Earthbender: When Toph enters, earthbend X, where X is the amount of mana spent to cast her.
// Land creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPH_GREATEST_EARTHBENDER,
        "Toph, Greatest Earthbender",
        "{2}{R}{G}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend_by(0, mana_spent_on(Objects::This)),
        )
        .with_text(
            "When Toph enters, earthbend X, where X is the amount of mana spent to cast her.",
        ),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with(Predicate::Type(vec![CardType::Land])),
        Keyword::DoubleStrike,
    ))
}
