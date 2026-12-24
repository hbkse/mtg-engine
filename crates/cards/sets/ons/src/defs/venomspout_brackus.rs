use crate::helpers::*;
use crate::ids::VENOMSPOUT_BRACKUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Venomspout Brackus: {1}{G}, {T}: This creature deals 5 damage to target attacking or blocking creature with flying.
// Morph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMSPOUT_BRACKUS,
        "Venomspout Brackus",
        "{6}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat()
                    .with_keyword(Keyword::Flying),
            )],
            Effect::damage(5, 0),
        )
        .with_text("{1}{G}, {T}: This creature deals 5 damage to target attacking or blocking creature with flying."),
    )
    .with_ability(Ability::morph("{3}{G}{G}"))
}
