use crate::helpers::*;
use crate::ids::FALKENRATH_FOREBEAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Falkenrath Forebear: Flying
// This creature can't block.
// Whenever this creature deals combat damage to a player, create a Blood token.
// {B}, Sacrifice two Blood tokens: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_FOREBEAR,
        "Falkenrath Forebear",
        "{2}{B}",
        &["Vampire"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("Whenever this creature deals combat damage to a player, create a Blood token."),
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{B}"),
            Cost::SacrificeMatching(blood_tokens_you_control()),
            Cost::SacrificeMatching(blood_tokens_you_control()),
        ],
        Effect::put_onto_battlefield(Objects::This),
        None,
        "{B}, Sacrifice two Blood tokens: Return this card from your graveyard to the battlefield.",
    ))
}
