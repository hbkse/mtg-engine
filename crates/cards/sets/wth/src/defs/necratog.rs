use crate::ids::NECRATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Necratog: Exile the top creature card of your graveyard: this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECRATOG, "Necratog", "{1}{B}{B}", &["Atog"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::ExileMatching(
                ObjectFilter::top_creature_card_of_your_graveyard(),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Exile the top creature card of your graveyard: this creature gets +2/+2 until end of turn."),
    )
}
