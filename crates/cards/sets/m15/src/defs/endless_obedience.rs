use crate::ids::ENDLESS_OBEDIENCE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Endless Obedience: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENDLESS_OBEDIENCE, "Endless Obedience", "{4}{B}{B}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
