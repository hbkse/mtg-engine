use crate::helpers::*;
use crate::ids::SUKI_KYOSHI_WARRIOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Suki, Kyoshi Warrior: Suki's power is equal to the number of creatures you control.
// Whenever Suki attacks, create a 1/1 white Ally creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUKI_KYOSHI_WARRIOR,
        "Suki, Kyoshi Warrior",
        "{2}{G/W}{G/W}",
        &["Human", "Warrior", "Ally"],
        0,
        4,
    )
    .legendary()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: count(creatures_you_control()),
        toughness: Amount::Fixed(4),
    }))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tla", token_ids::ALLY)),
                count: 1.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: it enters attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever Suki attacks, create a 1/1 white Ally creature token that's tapped and attacking."),
    )
}
