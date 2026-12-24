use crate::helpers::*;
use crate::ids::SCRAP_MASTERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scrap Mastery: Each player exiles all artifact cards from their graveyard, then sacrifices all artifacts they control, then puts all cards they exiled this way onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCRAP_MASTERY, "Scrap Mastery", "{3}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // The exiled cards, kept past the sacrifice (608.2c; the ruling).
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
            ))
            .named("exiled"),
            Effect::sacrifice_by(Objects::Matching(artifact()), PlayerRef::EachPlayer),
            Effect::performed_by(
                PlayerRef::EachPlayer,
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ),
        ]),
    )
}
