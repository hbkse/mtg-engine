use crate::helpers::*;
use crate::ids::CHATTERFANG_SQUIRREL_GENERAL;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chatterfang, Squirrel General: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// If one or more tokens would be created under your control, those tokens plus that many 1/1 green Squirrel creature tokens are created instead.
// {B}, Sacrifice X Squirrels: Target creature gets +X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHATTERFANG_SQUIRREL_GENERAL,
        "Chatterfang, Squirrel General",
        "{2}{G}",
        &["Squirrel", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Forestwalk])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::AlsoCreateThatMany(Box::new(token("mh2", token_ids::SQUIRREL))),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeX(ObjectFilter::permanent().subtype("Squirrel").you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Minus(Box::new(Amount::Fixed(0)), Box::new(Amount::X)),
            },
        )
        .with_text("{B}, Sacrifice X Squirrels: Target creature gets +X/-X until end of turn."),
    )
}
