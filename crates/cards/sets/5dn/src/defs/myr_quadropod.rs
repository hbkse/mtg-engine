use crate::helpers::*;
use crate::ids::MYR_QUADROPOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;

// Myr Quadropod: {3}: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_QUADROPOD, "Myr Quadropod", "{4}", &["Myr"], 1, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::SwitchPowerToughness,
                ),
            )
            .with_text("{3}: Switch this creature's power and toughness until end of turn."),
        )
}
