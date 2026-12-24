use crate::helpers::*;
use crate::ids::TRIARCH_PRAETORIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Triarch Praetorian: Flying
// Dynastic Codes — When this creature enters from a graveyard, you draw two cards and you lose 2 life.
// Unearth {4}{B} ({4}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIARCH_PRAETORIAN,
        "Triarch Praetorian",
        "{1}{B}",
        &["Necron"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::enters(ObjectFilter::attached_self()).from(FilterZone::Graveyard),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
        )
        .with_text("Dynastic Codes — When this creature enters from a graveyard, you draw two cards and you lose 2 life."),
    )
    .with_ability(Ability::unearth("{4}{B}"))
}
