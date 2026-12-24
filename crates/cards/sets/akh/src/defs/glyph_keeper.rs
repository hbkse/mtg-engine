use crate::ids::GLYPH_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Glyph Keeper: Flying
// Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.
// Embalm {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Sphinx with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLYPH_KEEPER, "Glyph Keeper", "{3}{U}{U}", &["Sphinx"], 5, 3).with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability."),
    ).with_ability(Ability::embalm("{5}{U}{U}"))
}
