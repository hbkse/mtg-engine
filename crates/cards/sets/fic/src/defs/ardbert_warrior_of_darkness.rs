use crate::helpers::*;
use crate::ids::ARDBERT_WARRIOR_OF_DARKNESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ardbert, Warrior of Darkness: Whenever you cast a white spell, put a +1/+1 counter on each legendary creature you control. They gain vigilance until end of turn.
// Whenever you cast a black spell, put a +1/+1 counter on each legendary creature you control. They gain menace until end of turn.
pub fn card() -> CardDefinition {
    let whenever_you_cast = |color: Color, keyword: Keyword| {
        let legends = || Objects::Matching(creatures_you_control().supertype(Supertype::Legendary));
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(color)),
            vec![],
            Effect::seq(vec![
                // "They" are the creatures that were legendary as it
                // resolved, whatever the counters did.
                Effect::call("they", legends()),
                plus_one_counter(Objects::named("they")),
                Effect::gain_keyword(Objects::named("they"), keyword),
            ]),
        )
    };
    CardDefinition::creature(ARDBERT_WARRIOR_OF_DARKNESS, "Ardbert, Warrior of Darkness", "{1}{W}{B}", &["Spirit", "Warrior"], 2, 2)
        .legendary()
        .with_ability(
            whenever_you_cast(Color::White, Keyword::Vigilance)
                .with_text("Whenever you cast a white spell, put a +1/+1 counter on each legendary creature you control. They gain vigilance until end of turn."),
        )
        .with_ability(
            whenever_you_cast(Color::Black, Keyword::Menace)
                .with_text("Whenever you cast a black spell, put a +1/+1 counter on each legendary creature you control. They gain menace until end of turn."),
        )
}
