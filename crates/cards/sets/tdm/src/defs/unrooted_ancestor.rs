use crate::helpers::*;
use crate::ids::UNROOTED_ANCESTOR;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Flash, Indestructible},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Unrooted Ancestor: Flash
// {1}, Sacrifice another creature: This creature gains indestructible until end of turn. Tap it. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNROOTED_ANCESTOR,
        "Unrooted Ancestor",
        "{2}{B}",
        &["Spirit", "Cleric"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{1}, Sacrifice another creature: This creature gains indestructible until end of turn. Tap it."),
    )
}
