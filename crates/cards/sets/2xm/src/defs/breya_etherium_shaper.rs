use crate::helpers::{artifact, mana, token};
use crate::ids::BREYA_ETHERIUM_SHAPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Breya, Etherium Shaper: When Breya enters, create two 1/1 blue Thopter artifact creature tokens with flying.
// {2}, Sacrifice two artifacts: Choose one —
// • Breya deals 3 damage to target player or planeswalker.
// • Target creature gets -4/-4 until end of turn.
// • You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BREYA_ETHERIUM_SHAPER, "Breya, Etherium Shaper", "{W}{U}{B}{R}", &["Human"], 4, 4)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("2xm", token_ids::THOPTER_1_1_BLUE),
                2,
            ))
            .with_text("When Breya enters, create two 1/1 blue Thopter artifact creature tokens with flying."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        vec![TargetSpec::player_or_planeswalker()],
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(3),
                        },
                    ),
                    SpellMode::new(vec![TargetSpec::creature()], Effect::pump(0, -4, -4)),
                    SpellMode::new(vec![], Effect::gain_life(5)),
                ],
                ..ActivatedAbility::new(
                    vec![
                        mana("{2}"),
                        Cost::SacrificeMatching(artifact().you_control()),
                        Cost::SacrificeMatching(artifact().you_control()),
                    ],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{2}, Sacrifice two artifacts: Choose one —\n• Breya deals 3 damage to target player or planeswalker.\n• Target creature gets -4/-4 until end of turn.\n• You gain 5 life."),
        )
}
