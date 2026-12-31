use crate::helpers::*;
use crate::ids::LORD_OF_THE_ACCURSED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lord of the Accursed: Other Zombies you control get +1/+1.
// {1}{B}, {T}: All Zombies gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_OF_THE_ACCURSED,
        "Lord of the Accursed",
        "{2}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().subtype("Zombie")),
                Keyword::Menace,
            ),
        )
        .with_text("{1}{B}, {T}: All Zombies gain menace until end of turn."),
    )
}
