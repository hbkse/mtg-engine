use crate::ids::KULRATH_MYSTIC;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kulrath Mystic: Whenever you cast a spell with mana value 4 or greater, this creature gets +2/+0 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULRATH_MYSTIC,
        "Kulrath Mystic",
        "{2}{U}",
        &["Elemental", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Vigilance),
            ]),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, this creature gets +2/+0 and gains vigilance until end of turn."),
    )
}
