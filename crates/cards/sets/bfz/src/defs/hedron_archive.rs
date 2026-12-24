use crate::helpers::*;
use crate::ids::HEDRON_ARCHIVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Hedron Archive: {T}: Add {C}{C}. {2}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEDRON_ARCHIVE, "Hedron Archive", "{4}")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Draw two cards."),
        )
}
