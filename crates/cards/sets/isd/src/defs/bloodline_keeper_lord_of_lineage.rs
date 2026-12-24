use crate::helpers::*;
use crate::ids::BLOODLINE_KEEPER_LORD_OF_LINEAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Bloodline Keeper: Flying
// {T}: Create a 2/2 black Vampire creature token with flying.
// {B}: Transform this creature. Activate only if you control five or more Vampires.
// // Lord of Lineage: Flying
// Other Vampire creatures you control get +2/+2.
// {T}: Create a 2/2 black Vampire creature token with flying.
pub fn card() -> CardDefinition {
    let make_vampire = || {
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("isd", token_ids::VAMPIRE_2_2_BLACK), 1),
        )
        .with_text("{T}: Create a 2/2 black Vampire creature token with flying.")
    };
    let lord = CardDefinition::creature(
        BLOODLINE_KEEPER_LORD_OF_LINEAGE,
        "Lord of Lineage",
        "",
        &["Vampire"],
        5,
        5,
    )
    .with_color_indicator(&[Color::Black])
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Vampire").other(),
        2,
        2,
    ))
    .with_ability(make_vampire());
    CardDefinition::creature(
        BLOODLINE_KEEPER_LORD_OF_LINEAGE,
        "Bloodline Keeper",
        "{2}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(make_vampire())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(control_at_least(
                ObjectFilter::permanent().you_control().subtype("Vampire"),
                5,
            )),
            ..ActivatedAbility::new(vec![mana("{B}")], vec![], Effect::Transform(Objects::This))
        })
        .with_text(
            "{B}: Transform this creature. Activate only if you control five or more Vampires.",
        ),
    )
    .with_back_face(lord)
}
