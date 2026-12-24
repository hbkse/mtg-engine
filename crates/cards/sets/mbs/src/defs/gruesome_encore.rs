use crate::helpers::*;
use crate::ids::GRUESOME_ENCORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Gruesome Encore: Put target creature card from an opponent's graveyard onto the battlefield under your control. It gains haste. Exile it at the beginning of the next end step. If that creature would leave the battlefield, exile it instead of putting it anywhere else.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRUESOME_ENCORE, "Gruesome Encore", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::Opponent),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Rule 611.2a: no duration, so it lasts as long as it's there.
            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
            // Rule 614.1a: if it would leave, exile it instead.
            Effect::exile_instead_of_leaving(Objects::named("entered")),
            // Rule 603.7c: the permanent put onto the battlefield, fixed now.
            at_next_end_step(Effect::exile(Objects::named("entered"))),
        ]),
    )
}
