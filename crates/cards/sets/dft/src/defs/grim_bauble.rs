use crate::helpers::*;
use crate::ids::GRIM_BAUBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Grim Bauble: When this artifact enters, target creature an opponent controls gets -2/-2 until end of turn.
// {2}{B}, {T}, Sacrifice this artifact: Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRIM_BAUBLE, "Grim Bauble", "{B}")
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::pump(0, -2, -2),
            )
            .with_text("When this artifact enters, target creature an opponent controls gets -2/-2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::surveil(2),
            )
            .with_text("{2}{B}, {T}, Sacrifice this artifact: Surveil 2."),
        )
}
