use crate::helpers::*;
use crate::ids::DARK_APOSTLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dark Apostle: Gift of Chaos — {3}, {T}: The next noncreature spell you cast this turn has cascade. (When you cast that spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_APOSTLE,
        "Dark Apostle",
        "{3}{R}",
        &["Astartes", "Warlock"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            // Rule 611.2f.
            Effect::NextSpellThisTurn {
                spells: noncreature_spell(),
                ability: Box::new(Ability::cascade()),
            },
        )
        .with_text(
            "Gift of Chaos — {3}, {T}: The next noncreature spell you cast this turn has cascade.",
        ),
    )
}
