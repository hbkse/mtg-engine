use crate::ids::SPELLJACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spelljack: Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard. You may play it without paying its mana cost for as long as it remains exiled. (If it has X in its mana cost, X is 0.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELLJACK, "Spelljack", "{3}{U}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            }
            .named("countered"),
            Effect::MayPlay {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("countered")),
                ),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: true,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
