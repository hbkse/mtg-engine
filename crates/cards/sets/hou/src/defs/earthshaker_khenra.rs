use crate::ids::EARTHSHAKER_KHENRA;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Haste
// When this creature enters, target creature with power less than or equal to this creature's power can't block this turn.
// Eternalize {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Jackal Warrior with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHSHAKER_KHENRA,
        "Earthshaker Khenra",
        "{1}{R}",
        &["Jackal", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature with power less than or equal to this creature's power can't block this turn."),
    )
    .with_ability(Ability::eternalize("{4}{R}{R}"))
}
