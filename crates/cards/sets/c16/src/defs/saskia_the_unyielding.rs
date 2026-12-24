use crate::helpers::*;
use crate::ids::SASKIA_THE_UNYIELDING;
use mtg_engine_core::ability::{Ability, DamageRecipient, EnterChoiceKind, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Saskia the Unyielding: Vigilance, haste
// As Saskia enters, choose a player.
// Whenever a creature you control deals combat damage to a player, it deals that much damage to the chosen player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SASKIA_THE_UNYIELDING,
        "Saskia the Unyielding",
        "{B}{R}{G}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::ChosenPlayer),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever a creature you control deals combat damage to a player, it deals that much damage to the chosen player.",
        ),
    )
}
