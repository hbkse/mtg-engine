use crate::helpers::*;
use crate::ids::SUPPLY_DROP;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Supply Drop: Flash
// When this artifact enters, target creature you control gets +2/+2 until end of turn.
// {4}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUPPLY_DROP, "Supply Drop", "{3}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 2, 2),
            )
            .with_text("When this artifact enters, target creature you control gets +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{4}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
