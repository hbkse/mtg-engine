use crate::helpers::*;
use crate::ids::BLOODMAD_VAMPIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Bloodmad Vampire: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODMAD_VAMPIRE,
        "Bloodmad Vampire",
        "{2}{R}",
        &["Vampire", "Berserker"],
        4,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
    // Rules 702.35a-b.
    .with_ability(Ability::madness("{1}{R}"))
}
