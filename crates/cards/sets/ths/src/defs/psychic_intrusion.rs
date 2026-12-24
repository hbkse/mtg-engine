use crate::ids::PSYCHIC_INTRUSION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Psychic Intrusion: Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it. You may cast that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_INTRUSION, "Psychic Intrusion", "{3}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 701.20a.
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by_target(0),
            )),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::MayPlay {
                what: Objects::named("taken"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    any_color: true,
                    ..Default::default()
                },
            },
        ]),
    )
}
