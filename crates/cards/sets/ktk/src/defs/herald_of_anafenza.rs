use crate::helpers::*;
use crate::ids::HERALD_OF_ANAFENZA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Herald of Anafenza: Outlast {2}{W} ({2}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Whenever you activate this creature's outlast ability, create a 1/1 white Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERALD_OF_ANAFENZA, "Herald of Anafenza", "{W}", &["Human", "Soldier"], 1, 2)
        .with_ability(Ability::outlast("{2}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::activates_outlast_of_this(),
                vec![],
                Effect::create_tokens(token("ktk", token_ids::WARRIOR_1_1_WHITE), 1),
            )
            .with_text("Whenever you activate this creature's outlast ability, create a 1/1 white Warrior creature token."),
        )
}
