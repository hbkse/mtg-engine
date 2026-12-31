use crate::helpers::*;
use crate::ids::SLIMEFOOT_THE_STOWAWAY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Slimefoot, the Stowaway: Whenever a Saproling you control dies, Slimefoot deals 1 damage to each opponent and you gain 1 life.
// {4}: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIMEFOOT_THE_STOWAWAY,
        "Slimefoot, the Stowaway",
        "{1}{B}{G}",
        &["Fungus"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Saproling").you_control()),
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever a Saproling you control dies, Slimefoot deals 1 damage to each opponent and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
        )
        .with_text("{4}: Create a 1/1 green Saproling creature token."),
    )
}
