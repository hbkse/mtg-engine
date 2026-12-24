use crate::helpers::*;
use crate::ids::BJORNA_NIGHTFALL_ALCHEMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bjorna, Nightfall Alchemist: {T}, Sacrifice an artifact: Bjorna, Nightfall Alchemist deals 1 damage to target creature. Goad that creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BJORNA_NIGHTFALL_ALCHEMIST, "Bjorna, Nightfall Alchemist", "{U}{R}", &["Human"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
                ],
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::damage(1, DamageTo::Target(0)), Effect::goad(Objects::Target(0))]),
            )
            .with_text("{T}, Sacrifice an artifact: Bjorna, Nightfall Alchemist deals 1 damage to target creature. Goad that creature."),
        )
}
