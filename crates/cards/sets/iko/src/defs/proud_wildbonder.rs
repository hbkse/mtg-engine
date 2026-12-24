use crate::helpers::*;
use crate::ids::PROUD_WILDBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Proud Wildbonder: Trample
// Creatures you control with trample have "You may have this creature assign its combat damage as though it weren't blocked."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROUD_WILDBONDER,
        "Proud Wildbonder",
        "{2}{R/G}{R/G}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_keyword(Keyword::Trample),
        ability: Box::new(assigns_damage_as_though_unblocked()),
    }))
}
