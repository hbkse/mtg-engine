use crate::helpers::*;
use crate::ids::CHANDRA_HEART_OF_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, Objects, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chandra, Heart of Fire: +1: Discard your hand, then exile the top three cards of your library. Until end of turn, you may play cards exiled this way.
// +1: Chandra deals 2 damage to any target.
// −9: Search your graveyard and library for any number of red instant and/or sorcery cards, exile them, then shuffle. You may cast them this turn. Add six {R}.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_HEART_OF_FIRE,
        "Chandra, Heart of Fire",
        "{3}{R}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                may_play_top(3, None, PlayUntil::EndOfTurn),
            ]),
        )
        .with_text("+1: Discard your hand, then exile the top three cards of your library. Until end of turn, you may play cards exiled this way."),
    )
    .with_ability(
        Ability::loyalty(1, vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_text("+1: Chandra deals 2 damage to any target."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::seq(vec![
                // Rule 701.23a: search, exile, then shuffle.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::Controller),
                        CardSource::LibraryOf(PlayerRef::Controller),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .color(Color::Red)
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }.named("taken"),
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 6])),
            ]),
        )
        .with_text("−9: Search your graveyard and library for any number of red instant and/or sorcery cards, exile them, then shuffle. You may cast them this turn. Add six {R}."),
    )
}
