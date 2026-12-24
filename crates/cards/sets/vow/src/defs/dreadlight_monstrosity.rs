use crate::helpers::*;
use crate::ids::DREADLIGHT_MONSTROSITY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dreadlight Monstrosity: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// {3}{U}{U}: This creature can't be blocked this turn. Activate only if you own a card in exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADLIGHT_MONSTROSITY,
        "Dreadlight Monstrosity",
        "{4}{U}{U}",
        &["Crab", "Horror"],
        5,
        5,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_exile().you_own()),
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}{U}{U}")],
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
        })
        .with_text("{3}{U}{U}: This creature can't be blocked this turn. Activate only if you own a card in exile."),
    )
}
