use crate::ids::ECHOCASTING_SYMPOSIUM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Echocasting Symposium: Target player creates a token that's a copy of target creature you control.
// Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a copy of it from exile without paying its mana cost at the beginning of each of your first main phases.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECHOCASTING_SYMPOSIUM, "Echocasting Symposium", "{4}{U}{U}")
        .with_subtypes(&["Lesson"])
        .with_keywords(&[Paradigm])
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::creature().you_control().separate_word(),
            ],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(1),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: Some(PlayerRef::Target(0)),
                except: Default::default(),
            },
        )
}
