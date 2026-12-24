use crate::helpers::*;
use crate::ids::STORM_THE_CITADEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Storm the Citadel: Until end of turn, creatures you control get +2/+2 and gain "Whenever this creature deals combat damage to a player or planeswalker, destroy target artifact or enchantment defending player controls."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_THE_CITADEL, "Storm the Citadel", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::triggered(
                    combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Enchantment])
                            .opponent_controls(),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_text("Whenever this creature deals combat damage to a player or planeswalker, destroy target artifact or enchantment defending player controls."),
            ),
        ]),
    )
}
