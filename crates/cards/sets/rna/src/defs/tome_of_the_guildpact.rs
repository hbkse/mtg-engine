use crate::helpers::*;
use crate::ids::TOME_OF_THE_GUILDPACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Tome of the Guildpact: Whenever you cast a multicolored spell, draw a card.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOME_OF_THE_GUILDPACT, "Tome of the Guildpact", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a multicolored spell, draw a card."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
