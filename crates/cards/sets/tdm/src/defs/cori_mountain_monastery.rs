use crate::helpers::*;
use crate::ids::CORI_MOUNTAIN_MONASTERY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Cori Mountain Monastery: This land enters tapped unless you control a Plains or an Island.
// {T}: Add {R}.
// {3}{R}, {T}: Exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::land(CORI_MOUNTAIN_MONASTERY, "Cori Mountain Monastery")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Plains")
                .subtype("Island"),
        )))
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}"), Cost::Tap],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            )
            .with_text("{3}{R}, {T}: Exile the top card of your library. Until the end of your next turn, you may play that card."),
        )
}
