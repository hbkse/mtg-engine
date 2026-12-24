use crate::ids::KHERU_SPELLSNATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kheru Spellsnatcher: Morph {4}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard. You may cast that card without paying its mana cost for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KHERU_SPELLSNATCHER, "Kheru Spellsnatcher", "{3}{U}", &["Snake", "Wizard"], 3, 3)
    .with_ability(Ability::morph("{4}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::Counter { target: Objects::Target(0), exile_instead: Some(ObjectFilter::spell()) }.named("countered"),
                Effect::MayPlay {
                    what: Objects::named("countered"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: true,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("When this creature is turned face up, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard. You may cast that card without paying its mana cost for as long as it remains exiled."),
    )
}
