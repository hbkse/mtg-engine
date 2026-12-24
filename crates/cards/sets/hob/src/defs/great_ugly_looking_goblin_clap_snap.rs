use crate::helpers::*;
use crate::ids::GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Great Ugly-Looking Goblin: Each creature you control with a +1/+1 counter on it has menace. (It can't be blocked except by two or more creatures.)
// // Clap! Snap!: Amass Goblins 2. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP,
        "Great Ugly-Looking Goblin",
        "{5}{B}",
        &["Goblin", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Menace)),
    }))
    .with_adventure(
        CardDefinition::sorcery(GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP, "Clap! Snap!", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::amass_you("Goblin", 2)),
    )
}
