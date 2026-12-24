use crate::helpers::*;
use crate::ids::THRANDUILS_DECREE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Thranduil's Decree: Counter target spell. If a permanent spell is countered this way, exile it instead of putting it into its owner's graveyard. You may cast that card without paying its mana cost for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRANDUILS_DECREE, "Thranduil's Decree", "{4}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES)),
            }
            .named("countered"),
            // "That card", only while it's in exile (a nonpermanent spell
            // went to its owner's graveyard).
            Effect::MayPlay {
                what: Objects::Matching(
                    permanent_card(FilterZone::Exile).among(Objects::named("countered")),
                ),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: true,
                cast_only: true,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
