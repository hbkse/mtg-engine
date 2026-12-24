use crate::ids::DUELISTS_HERITAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Duelist's Heritage: Whenever one or more creatures attack, you may have target attacking creature gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DUELISTS_HERITAGE, "Duelist's Heritage", "{2}{W}").with_ability(
        Ability::triggered(
            // Ruling: whichever player attacks.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(ObjectFilter::creature()),
            ),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Optional {
                effect: Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Keyword::DoubleStrike,
                )),
            },
        )
        .with_text(
            "Whenever one or more creatures attack, you may have target attacking creature gain double strike until end of turn.",
        ),
    )
}
