use crate::helpers::*;
use crate::ids::TROPHY_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trophy Hunter: {1}{G}: This creature deals 1 damage to target creature with flying.
// Whenever a creature with flying dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TROPHY_HUNTER, "Trophy Hunter", "{2}{G}", &["Human", "Archer"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::damage(1, 0),
            )
            .with_text("{1}{G}: This creature deals 1 damage to target creature with flying."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .damaged_by_source(),
                ),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever a creature with flying dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
        )
}
