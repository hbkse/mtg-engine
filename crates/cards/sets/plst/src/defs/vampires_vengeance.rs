use crate::helpers::*;
use crate::ids::VAMPIRES_VENGEANCE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vampires' Vengeance: Vampires' Vengeance deals 2 damage to each non-Vampire creature. Create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAMPIRES_VENGEANCE, "Vampires' Vengeance", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().not_subtype("Vampire")),
                amount: Amount::Fixed(2),
            },
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        ]),
    )
}
