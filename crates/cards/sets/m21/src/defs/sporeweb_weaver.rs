use crate::helpers::*;
use crate::ids::SPOREWEB_WEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sporeweb Weaver: Reach, hexproof from blue
// Whenever this creature is dealt damage, you gain 1 life and create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOREWEB_WEAVER,
        "Sporeweb Weaver",
        "{2}{G}",
        &["Spider"],
        1,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::create_tokens(token("m21", token_ids::SAPROLING), 1),
            ]),
        )
        .with_text("Whenever this creature is dealt damage, you gain 1 life and create a 1/1 green Saproling creature token."),
    )
}
