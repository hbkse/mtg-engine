use crate::helpers::*;
use crate::ids::DAUTHI_VOIDWALKER;
use mtg_engine_core::ability::{Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Dauthi Voidwalker: Shadow (This creature can block or be blocked by only creatures with shadow.)
// If a card would be put into an opponent's graveyard from anywhere, instead exile it with a void counter on it.
// {T}, Sacrifice this creature: Choose an exiled card an opponent owns with a void counter on it. You may play it this turn without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAUTHI_VOIDWALKER, "Dauthi Voidwalker", "{B}{B}", &["Dauthi", "Rogue"], 3, 2)
        .with_keywords(&[Keyword::Shadow])
        // Rules 614.1a / 122.6: a card, so not a token.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any)
                    .owned_by(ControllerFilter::Opponent)
                    .token(false),
            },
            instead: Instead::ExileWithCounters(vec![(named("void"), 1)]),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    // Rule 608.2d: not a target; chosen as it resolves.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        opponent_card_in_exile().with_counter(named("void")),
                        1,
                    )
                    .named("chosen"),
                    Effect::MayPlay {
                        what: Objects::named("chosen"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: true,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("{T}, Sacrifice this creature: Choose an exiled card an opponent owns with a void counter on it. You may play it this turn without paying its mana cost."),
        )
}
