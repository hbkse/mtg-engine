use crate::helpers::*;
use crate::ids::MUNITIONS_EXPERT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Munitions Expert: Flash
// When this creature enters, you may have it deal damage to target creature or planeswalker equal to the number of Goblins you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUNITIONS_EXPERT, "Munitions Expert", "{B}{R}", &["Goblin"], 1, 1)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(of_type("Goblin").you_control()),
                }),
            },
        )
        .with_text("When this creature enters, you may have it deal damage to target creature or planeswalker equal to the number of Goblins you control."),
    )
}
