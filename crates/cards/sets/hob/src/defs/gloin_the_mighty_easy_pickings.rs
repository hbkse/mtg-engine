use crate::helpers::*;
use crate::ids::GLOIN_THE_MIGHTY_EASY_PICKINGS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Glóin the Mighty: At the beginning of your first main phase, add {R}{R}.
// // Easy Pickings: Easy Pickings deals 1 damage to each creature your opponents control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOIN_THE_MIGHTY_EASY_PICKINGS,
        "Glóin the Mighty",
        "{3}{R}",
        &["Dwarf", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        )
        .with_text("At the beginning of your first main phase, add {R}{R}."),
    )
    .with_adventure(
        CardDefinition::sorcery(GLOIN_THE_MIGHTY_EASY_PICKINGS, "Easy Pickings", "{2}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(opponents_creatures()),
                    amount: Amount::Fixed(1),
                },
            ),
    )
}
