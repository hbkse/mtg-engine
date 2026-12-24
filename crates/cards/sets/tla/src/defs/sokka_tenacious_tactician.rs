use crate::helpers::*;
use crate::ids::SOKKA_TENACIOUS_TACTICIAN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sokka, Tenacious Tactician: Menace, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Other Allies you control have menace and prowess.
// Whenever you cast a noncreature spell, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    let other_allies = || {
        ObjectFilter::creature()
            .subtype("Ally")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        SOKKA_TENACIOUS_TACTICIAN,
        "Sokka, Tenacious Tactician",
        "{1}{U}{R}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(Ability::prowess())
    .with_ability(Ability::grant(other_allies(), Menace))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: other_allies(),
        ability: Box::new(Ability::prowess()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            create_ally(1),
        )
        .with_text(
            "Whenever you cast a noncreature spell, create a 1/1 white Ally creature token.",
        ),
    )
}
