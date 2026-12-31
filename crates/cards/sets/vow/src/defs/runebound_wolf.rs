use crate::helpers::*;
use crate::ids::RUNEBOUND_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Runebound Wolf: {3}{R}, {T}: This creature deals damage equal to the number of Wolves and Werewolves you control to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUNEBOUND_WOLF, "Runebound Wolf", "{1}{R}", &["Wolf"], 2, 2)
    .with_ability(Ability::activated(
        vec![mana("{3}{R}"), Cost::Tap],
        vec![TargetSpec::opponent()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::permanent().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])).you_control()),
        },
    )
    .with_text("{3}{R}, {T}: This creature deals damage equal to the number of Wolves and Werewolves you control to target opponent."))
}
